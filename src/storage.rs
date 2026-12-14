//! A single encrypted snapshot, replaced atomically. Model inputs and unfinished
//! drafts stay out of the snapshot. Never fall back to a plaintext file.
use crate::inbox::Inbox;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

const HEADER: &[u8] = b"PINKYWING\x01";
const FILENAME: &str = "inbox.enc";
const LIMIT: usize = 16 << 20;

pub struct Store {
    root: PathBuf,
    key: LessSafeKey,
    _lock: File,
}

type Result<T> = std::result::Result<T, ()>;

pub(crate) fn root() -> Result<PathBuf> {
    Ok(std::env::home_dir()
        .ok_or(())?
        .join("Library/Application Support/Pinkywing"))
}

#[cfg(target_os = "macos")]
fn keychain(create: bool) -> Result<Zeroizing<Vec<u8>>> {
    use security_framework::passwords::{get_generic_password, set_generic_password};
    use security_framework_sys::base::errSecItemNotFound;
    const SERVICE: &str = "dev.pinkywing.desktop";
    const ACCOUNT: &str = "local-inbox-v1";
    match get_generic_password(SERVICE, ACCOUNT) {
        Ok(bytes) => Ok(Zeroizing::new(bytes)),
        Err(e) if create && e.code() == errSecItemNotFound => {
            let mut bytes = Zeroizing::new(vec![0; AES_256_GCM.key_len()]);
            SystemRandom::new().fill(&mut bytes).map_err(|_| ())?;
            set_generic_password(SERVICE, ACCOUNT, &bytes).map_err(|_| ())?;
            Ok(bytes)
        }
        Err(_) => Err(()),
    }
}

#[cfg(not(target_os = "macos"))]
fn keychain(_: bool) -> Result<Zeroizing<Vec<u8>>> {
    Err(())
}

impl Store {
    pub fn restore() -> Result<Option<(Store, Inbox)>> {
        let path = root()?;
        if !path.join(FILENAME).try_exists().map_err(|_| ())? {
            return Ok(None);
        }
        let store = Self::acquire(&path, false, keychain)?;
        let inbox = store.load()?;
        Ok(Some((store, inbox)))
    }

    pub fn enable(inbox: &Inbox) -> Result<Self> {
        let store = Self::acquire(&root()?, true, keychain)?;
        store.write(inbox, true)?;
        Ok(store)
    }

    fn acquire(
        dir: &Path,
        create: bool,
        fetch: impl FnOnce(bool) -> Result<Zeroizing<Vec<u8>>>,
    ) -> Result<Self> {
        if create {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)
                .map_err(|_| ())?;
        }
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(dir.join(".lock"))
            .map_err(|_| ())?;
        lock.try_lock().map_err(|_| ())?;
        if dir.join(FILENAME).try_exists().map_err(|_| ())? == create {
            return Err(());
        }
        let raw = fetch(create)?;
        let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &raw).map_err(|_| ())?);
        Ok(Self {
            root: dir.to_owned(),
            key,
            _lock: lock,
        })
    }

    fn load(&self) -> Result<Inbox> {
        let path = self.root.join(FILENAME);
        if fs::metadata(&path).map_err(|_| ())?.len() > LIMIT as u64 {
            return Err(());
        }
        let mut bytes = Zeroizing::new(fs::read(path).map_err(|_| ())?);
        if !bytes.starts_with(HEADER) {
            return Err(());
        }
        let payload = &mut bytes[HEADER.len()..];
        let (nonce, ciphertext) = payload.split_at_mut_checked(NONCE_LEN).ok_or(())?;
        let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| ())?;
        let plaintext = self
            .key
            .open_in_place(nonce, Aad::from(HEADER), ciphertext)
            .map_err(|_| ())?;
        serde_json::from_slice(plaintext).map_err(|_| ())
    }

    pub fn remove_snapshot(&self) -> Result<()> {
        fs::remove_file(self.root.join(FILENAME)).map_err(|_| ())
    }

    pub fn save(&self, inbox: &Inbox) -> Result<()> {
        self.write(inbox, false)
    }

    fn write(&self, inbox: &Inbox, first: bool) -> Result<()> {
        let mut buf = Zeroizing::new(serde_json::to_vec(inbox).map_err(|_| ())?);
        if HEADER.len() + NONCE_LEN + buf.len() + AES_256_GCM.tag_len() > LIMIT {
            return Err(());
        }
        let mut nonce = [0; NONCE_LEN];
        SystemRandom::new().fill(&mut nonce).map_err(|_| ())?;
        self.key
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(HEADER),
                &mut *buf,
            )
            .map_err(|_| ())?;
        let path = self.root.join(FILENAME);
        let mut file = tempfile::NamedTempFile::new_in(&self.root).map_err(|_| ())?;
        for part in [HEADER, &nonce, &buf] {
            file.write_all(part).map_err(|_| ())?;
        }
        file.as_file().sync_all().map_err(|_| ())?;
        if first {
            file.persist_noclobber(path).map_err(|_| ())?;
        } else {
            file.persist(path).map_err(|_| ())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inbox::Filter;
    use std::os::unix::fs::PermissionsExt;

    fn test_key(_: bool) -> Result<Zeroizing<Vec<u8>>> {
        Ok(Zeroizing::new(vec![7; 32]))
    }

    #[test]
    fn restart_preserves_source_and_owner_without_storing_readable_text() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILENAME);
        let store = Store::acquire(dir.path(), true, test_key).unwrap();
        let mut inbox = Inbox::examples();
        store.write(&inbox, true).unwrap();
        let original = fs::read(&path).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
        assert!(!String::from_utf8_lossy(&original).contains("Noor Ali"));
        store.save(&inbox).unwrap();
        assert_ne!(original, fs::read(&path).unwrap());
        assert!(Store::acquire(dir.path(), false, test_key).is_err());
        inbox.set_done(4, true);
        store.save(&inbox).unwrap();
        drop(store);
        let reopened = Store::acquire(dir.path(), false, test_key).unwrap();
        let inbox = reopened.load().unwrap();
        let item = inbox.list(Filter::Done).next().unwrap();
        assert_eq!(item.contact, "Noor Ali");
        assert!(item.source.contains("updated quote"));
        assert_eq!(inbox.list(Filter::Waiting).count(), 1);
    }

    #[test]
    fn sample_never_replaces_a_saved_inbox_and_disabling_requires_confirmation() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::acquire(dir.path(), true, test_key).unwrap();
        store.write(&Inbox::default(), true).unwrap();
        let mut state = crate::Pinkywing {
            store: Some(store),
            ..Default::default()
        };
        state.examples();
        state.changed();
        assert!(state.store.as_ref().unwrap().load().unwrap().is_empty());
        state.leave_sample();
        state.compose();
        state.draft.as_mut().unwrap().title = rune::TextEdit::new("Review the itinerary");
        state.save();
        assert!(!state.store.as_ref().unwrap().load().unwrap().is_empty());
        state.disable_storage();
        assert!(dir.path().join(FILENAME).exists());
        state.confirm_disable = true;
        state.disable_storage();
        assert!(state.store.is_none());
        assert!(!dir.path().join(FILENAME).exists());
        assert!(!state.inbox.is_empty());
    }

    #[test]
    fn wrong_key_corruption_or_denied_access_cannot_reset_an_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::acquire(dir.path(), true, test_key).unwrap();
        store.write(&Inbox::examples(), true).unwrap();
        drop(store);
        let path = dir.path().join(FILENAME);
        let mut original = fs::read(&path).unwrap();
        assert!(Store::acquire(dir.path(), false, |_| Err(())).is_err());
        assert!(Store::acquire(dir.path(), true, test_key).is_err());
        let wrong = Store::acquire(dir.path(), false, |_| Ok(Zeroizing::new(vec![8; 32]))).unwrap();
        assert!(wrong.load().is_err());
        drop(wrong);
        assert_eq!(fs::read(&path).unwrap(), original);
        let store = Store::acquire(dir.path(), false, test_key).unwrap();
        *original.last_mut().unwrap() ^= 1;
        fs::write(&path, &original).unwrap();
        assert!(store.load().is_err());
        fs::write(&path, HEADER).unwrap();
        assert!(store.load().is_err());
    }
}

use crate::{Pinkywing, storage};
use serde::{Deserialize, Serialize};
use std::fs;
use std::os::unix::fs::DirBuilderExt;

#[derive(Default, Copy, Clone, Serialize, Deserialize, PartialEq, Debug)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub theme: Theme,
    pub introduced: bool,
    pub sounds: bool,
    pub notifications: bool,
    pub briefings: bool,
    pub shortcut: bool,
    pub focus: bool,
    pub still: bool,
    pub feather: crate::bird::Feather,
}

impl Preferences {
    pub fn load() -> Self {
        storage::root()
            .ok()
            .and_then(|dir| fs::read(dir.join("preferences.json")).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default()
    }

    fn save(&self) -> Result<(), ()> {
        let dir = storage::root()?;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .map_err(|_| ())?;
        let file = tempfile::NamedTempFile::new_in(&dir).map_err(|_| ())?;
        serde_json::to_writer(&file, self).map_err(|_| ())?;
        file.persist(dir.join("preferences.json")).map_err(|_| ())?;
        Ok(())
    }
}

impl Pinkywing {
    pub fn finish_intro(&mut self) {
        self.intro = false;
        self.preferences.introduced = true;
        self.save_preferences();
    }
    pub fn show_settings(&mut self) {
        self.settings_open = true;
        self.read_login_status();
    }
    pub fn save_preferences(&mut self) {
        if self.handle.is_some() && self.preferences.save().is_err() {
            self.notice = Some("Could not save settings. Changes apply until you quit.");
        }
    }

    pub fn toggle_focus(&mut self) {
        self.preferences.focus = !self.preferences.focus;
        if let Some(panel) = &self.overlay {
            if self.preferences.focus {
                panel.hide();
                panel.update(|s, _| s.dismiss());
            } else {
                panel.show();
            }
        }
        self.save_preferences();
        self.sync_notch();
    }

    pub fn register_capture(&mut self) {
        let Some(app) = &self.handle else { return };
        if self.shortcut.is_some() {
            return;
        }
        match app.register_shortcut("alt+space".parse().expect("Option Space"), |s, _| {
            s.read_selection()
        }) {
            Ok(id) => self.shortcut = Some(id),
            Err(_) => {
                self.notice =
                    Some("Option Space is unavailable. Use the menu bar or paste instead.")
            }
        }
    }

    pub fn toggle_shortcut(&mut self) {
        let Some(app) = &self.handle else { return };
        if let Some(id) = self.shortcut {
            if app.unregister_shortcut(id).is_err() {
                self.notice = Some("Could not release Option Space. Restart Pinkywing.");
                return;
            }
            self.shortcut = None;
            self.notice = Some("Option Space is off.");
        } else {
            self.register_capture();
            if self.shortcut.is_some() {
                self.notice =
                    Some("Option Space is on. Select a chat message and press the shortcut.");
            }
        }
        self.preferences.shortcut = self.shortcut.is_some();
        self.save_preferences();
    }
}

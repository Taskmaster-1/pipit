//! Manual capture. Only the menu action or its opt-in shortcut may start a read, and only the permission
//! button may request Accessibility access. No selection text travels in argv.
use crate::inbox::Channel;
use crate::{Message, Pinkywing};
use rune::TextEdit;
use serde::Deserialize;
use std::process::{Command, Stdio};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub chat: Channel,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Unsupported,
    Permission,
    Missing,
    Protected,
    Oversized,
    Changed,
    Unavailable,
}

impl Failure {
    pub fn hint(self) -> &'static str {
        match self {
            Self::Unsupported => {
                "Select a message in Slack, WhatsApp or Apple Mail first. You can also paste text here."
            }
            Self::Permission => {
                "Reading a selection needs Accessibility access. You can paste here without granting it."
            }
            Self::Missing => {
                "No selected text was available. Highlight one message and try again, or paste it here."
            }
            Self::Protected => {
                "Pinkywing skipped a protected field. Select a regular chat message."
            }
            Self::Oversized => "That selection is too long. Select just one short message.",
            Self::Changed => "The active app changed. Select the message and try again.",
            Self::Unavailable => {
                "Selection capture is unavailable. Use the bundled Mac app or paste a message here."
            }
        }
    }
}

fn helper() -> Result<Command, Failure> {
    let exe = std::env::current_exe().map_err(|_| Failure::Unavailable)?;
    let dir = exe
        .parent()
        .filter(|d| d.ends_with("Contents/MacOS"))
        .ok_or(Failure::Unavailable)?;
    let mut command = Command::new(dir.join("pinkywing-capture"));
    command.stdin(Stdio::null()).stderr(Stdio::null());
    Ok(command)
}

fn decode(status: Option<i32>, bytes: &[u8]) -> Result<Selection, Failure> {
    match status {
        Some(0) => {
            let selection: Selection =
                serde_json::from_slice(bytes).map_err(|_| Failure::Unavailable)?;
            if selection.text.len() > 6000 {
                return Err(Failure::Oversized);
            }
            if selection.text.trim().is_empty() || selection.text.contains('\0') {
                return Err(Failure::Missing);
            }
            Ok(selection)
        }
        Some(10) => Err(Failure::Unsupported),
        Some(11) => Err(Failure::Permission),
        Some(12) => Err(Failure::Missing),
        Some(13) => Err(Failure::Protected),
        Some(14) => Err(Failure::Oversized),
        Some(15) => Err(Failure::Changed),
        _ => Err(Failure::Unavailable),
    }
}

fn read() -> Result<Selection, Failure> {
    let out = helper()?
        .arg("--selection")
        .output()
        .map_err(|_| Failure::Unavailable)?;
    decode(out.status.code(), &out.stdout)
}

impl Pinkywing {
    pub fn request_permission(&mut self) {
        if self.handle.is_none()
            || self.message.as_ref().and_then(|m| m.problem) != Some(Failure::Permission)
        {
            return;
        }
        std::thread::spawn(|| {
            if let Ok(mut helper) = helper() {
                let _ = helper.arg("--permission").stdout(Stdio::null()).status();
            }
        });
    }

    pub fn read_selection(&mut self) {
        let Some(app) = self.handle.clone() else {
            return;
        };
        if self.capturing.is_some() {
            return;
        }
        if !self.can_capture() {
            self.capture_blocked = true;
            app.open();
            return;
        }
        self.request += 1;
        let ticket = self.request;
        self.capturing = Some(ticket);
        std::thread::spawn(move || {
            let result = read();
            app.update(move |s, _| s.finish_selection(ticket, result));
            app.open();
        });
    }

    fn can_capture(&self) -> bool {
        !self.example
            && self.draft.is_none()
            && self
                .message
                .as_ref()
                .is_none_or(|m| m.source.text.is_empty() && m.pending.is_none())
    }

    fn finish_selection(&mut self, ticket: u64, result: Result<Selection, Failure>) {
        if self.capturing != Some(ticket) {
            return;
        }
        self.capturing = None;
        if !self.can_capture() {
            self.capture_blocked = true;
            return;
        }
        self.settings_open = false;
        self.intro = false;
        self.briefing = false;
        self.capture_blocked = false;
        if result.is_ok() {
            self.react(crate::bird::Gesture::Capture);
        }
        self.message = Some(match result {
            Ok(selection) => Message {
                source: TextEdit::new(selection.text),
                channel: Some(selection.chat),
                direction: None,
                ..Default::default()
            },
            Err(err) => Message {
                problem: Some(err),
                ..Default::default()
            },
        });
    }

    pub fn preview_selection(&mut self) {
        self.capturing = Some(1);
        self.finish_selection(
            1,
            Ok(Selection {
                chat: Channel::Slack,
                text: "Could you send the updated timeline before Monday’s meeting?".into(),
            }),
        );
    }

    pub fn preview_permission(&mut self) {
        self.capturing = Some(1);
        self.finish_selection(1, Err(Failure::Permission));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_capture_respects_existing_work_and_samples() {
        let mut s = Pinkywing::default();
        assert!(s.can_capture());
        s.compose();
        assert!(!s.can_capture());
        s.draft = None;
        s.preview_selection();
        assert!(!s.can_capture());
        s.message = None;
        s.examples();
        assert!(!s.can_capture());
        assert!(!crate::settings::Preferences::default().shortcut);
        assert!("alt+space".parse::<rune::Shortcut>().is_ok());
    }

    #[test]
    fn validates_helper_result_before_showing_text() {
        let good = br#"{"chat":"whatsapp","text":"Please check the deck."}"#;
        assert_eq!(decode(Some(0), good).unwrap().chat, Channel::WhatsApp);
        assert_eq!(decode(Some(11), good).err(), Some(Failure::Permission));
        assert!(decode(Some(0), br#"{"chat":"browser","text":"no"}"#).is_err());
        assert!(decode(Some(0), br#"{"chat":"slack","text":" "}"#).is_err());
        assert!(decode(None, good).is_err());
    }

    #[test]
    fn late_result_never_replaces_work_or_enters_a_sample() {
        let mut app = Pinkywing::default();
        app.compose();
        app.preview_selection();
        assert!(app.draft.is_some() && app.message.is_none());
        app.draft = None;
        app.examples();
        app.preview_selection();
        assert!(app.message.is_none());
        app.leave_sample();
        app.preview_permission();
        app.message.as_mut().unwrap().source = TextEdit::new("I typed this myself");
        app.preview_selection();
        assert_eq!(
            app.message.as_ref().unwrap().source.text,
            "I typed this myself"
        );
    }
}

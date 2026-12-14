//! Small, explicit operations in the ad hoc or Developer ID signed bundle.
use crate::{Pinkywing, inbox::Item};
use chrono::{DateTime, Days, Local};
use serde::Serialize;
use std::{
    io::Write,
    process::{Command, Stdio},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Export {
    Event,
    Reminder,
    Mail,
}
#[derive(Serialize)]
struct Payload {
    text: String,
    when: Option<i64>,
}
impl Export {
    fn payload(self, item: &Item, now: i64) -> Result<(&'static str, Payload), &'static str> {
        let (command, text, when) = match self {
            Self::Event => {
                if item.reminder.is_none_or(|ts| ts <= now) {
                    return Err("Set a future reminder time before adding a calendar event.");
                }
                ("event", item.title.clone(), item.reminder)
            }
            Self::Reminder => ("reminder", item.title.clone(), item.reminder),
            Self::Mail => ("mail", item.suggested_reply(), None),
        };
        Ok((command, Payload { text, when }))
    }
}

fn run(op: &str, value: Option<Payload>) -> Option<i32> {
    let path = std::env::current_exe().ok()?;
    let bin = path.parent().filter(|p| p.ends_with("Contents/MacOS"))?;
    let mut child = Command::new(bin.join("pinkywing-service"))
        .arg(op)
        .stdin(if value.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if let Some(value) = value {
        let result = child
            .stdin
            .take()
            .and_then(|mut pipe| pipe.write_all(&serde_json::to_vec(&value).ok()?).ok());
        if result.is_none() {
            let _ = child.wait();
            return None;
        }
    }
    child.wait().ok()?.code()
}

#[derive(Default)]
pub struct Services {
    pub login: bool,
    pub busy: bool,
    notified: std::collections::HashSet<(usize, i64)>,
    briefing: Option<(i64, &'static str)>,
}

fn next_briefing(now: DateTime<Local>) -> Option<(i64, &'static str)> {
    [0, 1]
        .into_iter()
        .flat_map(|days| [(days, 9, "morning"), (days, 17, "evening")])
        .find_map(|(days, hour, name)| {
            let ts = now
                .date_naive()
                .checked_add_days(Days::new(days))?
                .and_hms_opt(hour, 0, 0)?
                .and_local_timezone(Local)
                .single()?;
            (ts > now).then_some((ts.timestamp(), name))
        })
}

impl Pinkywing {
    pub fn read_login_status(&self) {
        if let Some(handle) = self.handle.clone() {
            std::thread::spawn(move || {
                let enabled = run("login-status", None) == Some(0);
                handle.update(move |s, _| {
                    if !s.services.busy {
                        s.services.login = enabled;
                    }
                });
            });
        }
    }
    pub fn toggle_login(&mut self) {
        self.service(
            if self.services.login {
                "login-off"
            } else {
                "login-on"
            },
            None,
        );
    }
    pub fn toggle_notifications(&mut self) {
        if self.preferences.notifications {
            self.preferences.notifications = false;
            self.preferences.briefings = false;
            self.save_preferences();
            self.sync_notch();
        } else {
            self.service("authorize", None);
        }
    }
    pub fn export(&mut self, id: usize, kind: Export) {
        if self.example {
            self.notice = Some("Leave the sample inbox before exporting.");
            return;
        }
        let Some(item) = self.inbox.get(id) else {
            return;
        };
        match kind.payload(item, crate::reminders::now()) {
            Ok((op, data)) => self.service(op, Some(data)),
            Err(note) => self.notice = Some(note),
        }
    }
    fn service(&mut self, op: &'static str, data: Option<Payload>) {
        if self.services.busy {
            return;
        }
        let Some(handle) = self.handle.clone() else {
            return;
        };
        self.services.busy = true;
        self.notice = Some("Waiting for macOS…");
        std::thread::spawn(move || {
            let result = run(op, data);
            handle.update(move |s, _| {
                s.services.busy = false;
                s.notice = Some(match result {
                    Some(0) => match op {
                        "authorize" => {
                            s.preferences.notifications = true;
                            "Notifications enabled."
                        }
                        "login-on" => {
                            s.services.login = true;
                            "Pinkywing will open at login."
                        }
                        "login-off" => {
                            s.services.login = false;
                            "Launch at login is off."
                        }
                        "event" => "Added a 30-minute event to your default calendar.",
                        "reminder" => "Added to your default reminders list.",
                        _ => "Email draft opened. Review it in your mail app.",
                    },
                    Some(11) => "Approve Pinkywing in Login Items in System Settings.",
                    Some(12) => "Permission denied. Review Pinkywing in System Settings.",
                    Some(15) => "Set a future reminder before creating an event.",
                    None | Some(5) => "Run the bundled Pinkywing.app to use this feature.",
                    _ => {
                        "macOS could not complete this action. Check permissions and default apps."
                    }
                });
                if result == Some(0) && op == "authorize" {
                    s.save_preferences();
                    s.sync_notch();
                }
            });
        });
    }

    pub fn check_alerts(&mut self, now: i64) -> Option<i64> {
        let next = self.inbox.next_alarm(now);
        if !self.preferences.notifications
            || self.preferences.focus
            || self.example
            || self.handle.is_none()
        {
            self.services.briefing = None;
            return next;
        }
        let due = self
            .inbox
            .due(now)
            .filter_map(|i| Some((i.id, i.reminder?)))
            .collect::<std::collections::HashSet<_>>();
        if !due.is_subset(&self.services.notified) {
            let op = if self.preferences.sounds {
                "due-sound"
            } else {
                "due"
            };
            std::thread::spawn(move || run(op, None));
        }
        self.services.notified = due;
        if !self.preferences.briefings {
            self.services.briefing = None;
            return next;
        }
        if let Some((ts, op)) = self.services.briefing
            && ts <= now
            && now - ts < 3600
        {
            std::thread::spawn(move || run(op, None));
        }
        self.services.briefing = next_briefing(Local::now());
        next.into_iter()
            .chain(self.services.briefing.map(|(ts, _)| ts))
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inbox::Inbox;
    use chrono::TimeZone;
    #[test]
    fn calendar_needs_future_time_and_never_gets_original() {
        let mut inbox = Inbox::examples();
        assert!(Export::Event.payload(inbox.get(4).unwrap(), 1).is_err());
        inbox.set_reminder(4, Some(800));
        let item = inbox.get(4).unwrap();
        let (_, value) = Export::Event.payload(item, 1).unwrap();
        assert_eq!(value.text, item.title);
        assert!(
            !serde_json::to_string(&value)
                .unwrap()
                .contains(&item.source)
        );
        assert!(Export::Mail.payload(item, 1).unwrap().1.when.is_none());
    }
    #[test]
    fn briefings_follow_local_calendar() {
        let now = Local.with_ymd_and_hms(2026, 12, 31, 18, 0, 0).unwrap();
        let morning = Local.with_ymd_and_hms(2027, 1, 1, 9, 0, 0).unwrap();
        assert_eq!(next_briefing(now), Some((morning.timestamp(), "morning")));
        assert_eq!(next_briefing(morning).unwrap().1, "evening");
    }
}

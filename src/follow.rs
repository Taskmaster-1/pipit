//! Derive follow-ups from confirmed local items only.
use crate::Pinkywing;
use crate::inbox::{Filter, Inbox, Item, Owner};
use chrono::{Local, TimeZone};

impl Item {
    pub fn needs_follow_up(&self, now: i64) -> bool {
        !self.done
            && self.owner == Owner::Them
            && self.reminder.map_or_else(
                || {
                    self.created
                        .is_some_and(|at| now.saturating_sub(at) >= 48 * 3600)
                },
                |at| at <= now,
            )
    }

    pub fn suggested_reply(&self) -> String {
        let greeting = match self.contact.split_whitespace().next() {
            Some(w) => format!("Hi {w},"),
            None => "Hi,".to_owned(),
        };
        if self.owner == Owner::Them {
            format!(
                "{greeting} do you have an update on “{}”? Let me know if you need anything from me.",
                self.title
            )
        } else {
            format!(
                "{greeting} I’m following up on “{}”. I’ll let you know when it’s ready.",
                self.title
            )
        }
    }
}
impl Inbox {
    pub fn related<'a>(&'a self, item: &'a Item) -> impl Iterator<Item = &'a Item> {
        Filter::ALL
            .into_iter()
            .flat_map(|f| self.list(f))
            .filter(move |i| {
                i.id != item.id
                    && !item.contact.is_empty()
                    && i.channel == item.channel
                    && i.contact.to_lowercase() == item.contact.to_lowercase()
            })
    }

    pub fn completed_today(&self) -> usize {
        let today = Local::now().date_naive();
        self.list(Filter::Done)
            .filter(|i| {
                i.completed
                    .and_then(|ts| Local.timestamp_opt(ts, 0).single())
                    .is_some_and(|dt| dt.date_naive() == today)
            })
            .count()
    }
}

impl Pinkywing {
    pub fn copy_reply(&mut self, id: usize) {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let Some(item) = self.inbox.get(id) else {
            return;
        };
        let text = item.suggested_reply();
        let result = Command::new("/usr/bin/pbcopy")
            .stdin(Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                if let Some(mut input) = child.stdin.take() {
                    input.write_all(text.as_bytes())?;
                }
                child.wait()
            });
        self.notice = Some(if result.is_ok_and(|r| r.success()) {
            "Draft copied. Review before sending."
        } else {
            "Could not copy this draft."
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nudge_only_when_waiting_and_related_contacts_are_explicit() {
        let mut inbox = Inbox::examples();
        let id = inbox
            .add("Studio deposit", "leah chen", "", Owner::Them)
            .unwrap();
        let i = inbox.get(id).unwrap();
        let t = i.created.unwrap() + 48 * 3600;
        assert!(!i.needs_follow_up(t - 1));
        assert!(i.needs_follow_up(t));
        assert_eq!(inbox.related(i).next().unwrap().id, 1);
        assert!(i.suggested_reply().contains("Studio deposit"));
        inbox.set_reminder(id, Some(t + 1));
        assert!(!inbox.get(id).unwrap().needs_follow_up(t));
        inbox.set_done(id, true);
        assert!(!inbox.get(id).unwrap().needs_follow_up(t + 2));
        assert!(inbox.completed_today() > 0);
    }
}

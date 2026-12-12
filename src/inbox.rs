use crate::suggest::Direction;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Owner {
    #[default]
    Me,
    Them,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    Mine,
    Waiting,
    Done,
}

impl Filter {
    pub const ALL: [Self; 3] = [Self::Mine, Self::Waiting, Self::Done];

    pub fn name(self) -> &'static str {
        match self {
            Self::Mine => "I owe",
            Self::Waiting => "Waiting",
            Self::Done => "Done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Slack,
    WhatsApp,
}

impl Channel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Slack => "Slack",
            Self::WhatsApp => "WhatsApp",
        }
    }

    pub fn caption(channel: Option<Self>) -> String {
        channel.map_or_else(
            || "Original message".into(),
            |c| format!("Original message  ·  {}", c.label()),
        )
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: usize,
    pub title: String,
    pub contact: String,
    pub source: String,
    pub owner: Owner,
    pub done: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel: Option<Channel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<Direction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminder: Option<i64>,
}

impl Item {
    pub fn filter(&self) -> Filter {
        match (self.done, self.owner) {
            (true, _) => Filter::Done,
            (false, Owner::Me) => Filter::Mine,
            (false, Owner::Them) => Filter::Waiting,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Inbox {
    items: Vec<Item>,
}

impl Inbox {
    pub fn list(&self, filter: Filter) -> impl Iterator<Item = &Item> {
        self.items
            .iter()
            .rev()
            .filter(move |i| i.filter() == filter)
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn add(&mut self, title: &str, contact: &str, source: &str, owner: Owner) -> Option<usize> {
        self.add_from(title, contact, source, owner, None, None)
    }

    pub fn add_from(
        &mut self,
        title: &str,
        contact: &str,
        source: &str,
        owner: Owner,
        channel: Option<Channel>,
        direction: Option<Direction>,
    ) -> Option<usize> {
        let title = title.trim();
        if title.is_empty() {
            return None;
        }
        let id = self.items.len();
        self.items.push(Item {
            id,
            title: title.to_owned(),
            contact: contact.trim().to_owned(),
            source: source.trim().to_owned(),
            owner,
            done: false,
            channel,
            direction,
            reply: None,
            reminder: None,
        });
        Some(id)
    }

    pub fn get(&self, id: usize) -> Option<&Item> {
        self.items.get(id)
    }

    pub fn set_reminder(&mut self, id: usize, at: Option<i64>) {
        if let Some(item) = self.items.get_mut(id)
            && !item.done
        {
            item.reminder = at;
        }
    }

    pub fn resolve(&mut self, id: usize, reply: &str) {
        if let Some(item) = self.items.get_mut(id) {
            item.done = true;
            item.reminder = None;
            item.reply = Some(reply.trim().to_string());
        }
    }

    pub fn set_done(&mut self, id: usize, done: bool) {
        if let Some(item) = self.items.get_mut(id) {
            item.done = done;
            item.reminder = None;
            if !done {
                item.reply = None;
            }
        }
    }

    pub fn examples() -> Self {
        let mut inbox = Self::default();
        inbox.add(
            "Share the guest list",
            "Riya Kapoor",
            "Could you share the final guest list with me?",
            Owner::Me,
        );
        inbox.set_done(0, true);
        inbox.add(
            "Confirm the studio booking",
            "Leah Chen",
            "I’ll check with the studio and let you know on Monday.",
            Owner::Them,
        );
        inbox.add(
            "Review the homepage copy",
            "Aarav Shah",
            "Any thoughts on the new headline before we publish?",
            Owner::Me,
        );
        inbox.add(
            "Introduce Mira to the designer",
            "Mira Das",
            "Can you put me in touch with your designer?",
            Owner::Me,
        );
        inbox.add(
            "Send the revised proposal",
            "Noor Ali",
            "Could you send me the updated quote by Friday? Please include the new delivery dates.",
            Owner::Me,
        );
        inbox
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolving_and_reopening_preserves_owner_and_evidence() {
        let mut inbox = Inbox::default();
        let id = inbox
            .add(" Book ", " Lee ", "I'll book it", Owner::Them)
            .unwrap();
        inbox.set_done(id, true);
        inbox.set_done(id, true);
        assert_eq!(inbox.list(Filter::Done).count(), 1);
        assert_eq!(inbox.list(Filter::Waiting).count(), 0);
        inbox.set_done(id, false);
        let item = inbox.list(Filter::Waiting).next().unwrap();
        assert_eq!(item.contact, "Lee");
        assert_eq!(item.source, "I'll book it");
        assert_eq!(item.title, "Book");
    }

    #[test]
    fn repeated_titles_are_independent_and_blank_items_are_ignored() {
        let mut inbox = Inbox::default();
        assert_eq!(inbox.add("  ", "", "", Owner::Me), None);
        inbox.add("Reply", "Alex", "", Owner::Me);
        inbox.add("Reply", "Max", "", Owner::Me);
        inbox.set_done(0, true);
        assert_eq!(inbox.list(Filter::Mine).next().unwrap().contact, "Max");
    }
}

//! Local suggestions only. A message alone cannot establish who was in the
//! conversation or whether an attachment was delivered. The user decides.
use crate::inbox::{Channel, Filter, Inbox, Item};
use crate::suggest::Direction;
use crate::{Message, Pinkywing};
use rune::TextEdit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Existing(usize),
    Completion(usize),
}

impl Offer {
    pub fn id(self) -> usize {
        match self {
            Offer::Existing(id) | Offer::Completion(id) => id,
        }
    }
}

fn key(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
        .replace('’', "'")
}

fn words(s: &str) -> Vec<&str> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .collect()
}

fn contains_any(tokens: &[&str], choices: &[&str]) -> bool {
    tokens.iter().any(|word| choices.contains(word))
}

#[derive(Debug)]
enum Action {
    Deliver,
    Confirm,
    Approve,
    Review,
    Book,
}

impl Action {
    fn completed(reply: &str, tokens: &[&str]) -> Option<Self> {
        if reply.contains(['?', '？'])
            || tokens
                .iter()
                .any(|w| w.ends_with("n't") || w.ends_with("'ll"))
            || contains_any(
                tokens,
                &[
                    "not", "never", "no", "will", "going", "later", "tomorrow", "soon", "maybe",
                    "if", "once", "draft", "failed", "unsent", "missing", "wrong", "pending",
                    "almost", "waiting", "but", "instead", "still", "except", "without", "yet",
                ],
            )
        {
            return None;
        }
        if contains_any(
            tokens,
            &[
                "sent",
                "shared",
                "attached",
                "uploaded",
                "delivered",
                "forwarded",
            ],
        ) || reply.starts_with("here is ")
            || reply.starts_with("here's ")
        {
            Some(Self::Deliver)
        } else if tokens.contains(&"confirmed") {
            Some(Self::Confirm)
        } else if tokens.contains(&"approved") {
            Some(Self::Approve)
        } else if tokens.contains(&"reviewed") {
            Some(Self::Review)
        } else if tokens.contains(&"booked") {
            Some(Self::Book)
        } else {
            None
        }
    }

    fn matches(&self, item: &Item, reply: &[&str]) -> bool {
        let verbs: &[&str] = match self {
            Self::Deliver => &["send", "share", "attach", "upload", "deliver", "forward"],
            Self::Confirm => &["confirm"],
            Self::Approve => &["approve"],
            Self::Review => &["review"],
            Self::Book => &["book"],
        };
        let request = key(if item.source.is_empty() {
            &item.title
        } else {
            &item.source
        });
        let terms = words(&request);
        if !contains_any(&terms, verbs) {
            return false;
        }
        // Require a concrete, shared object. A date or an adjective alone is not enough.
        const OBJECTS: &[&str] = &[
            "quote",
            "proposal",
            "timeline",
            "contract",
            "invoice",
            "deck",
            "slides",
            "report",
            "itinerary",
            "booking",
            "reservation",
            "copy",
            "design",
            "budget",
            "agenda",
            "brief",
            "brochure",
            "estimate",
            "recording",
            "spreadsheet",
            "schedule",
            "venue",
            "mockup",
            "presentation",
            "receipt",
            "list",
            "link",
            "plan",
            "document",
            "spec",
            "pdf",
        ];
        let mut objects = terms
            .iter()
            .filter(|term| OBJECTS.contains(term))
            .peekable();
        objects.peek().is_some() && objects.all(|object| reply.contains(object))
    }
}

impl Inbox {
    pub fn offer(
        &self,
        source: &str,
        direction: Direction,
        channel: Option<Channel>,
    ) -> Option<Offer> {
        if source.len() > 6000 || source.trim().is_empty() {
            return None;
        }
        let message = key(source);
        let same_source = |item: &&Item| item.channel == channel;
        let mut repeats = Filter::ALL
            .into_iter()
            .flat_map(|filter| self.list(filter))
            .filter(same_source)
            .filter(|item| {
                item.direction.is_none_or(|d| d == direction) && key(&item.source) == message
            });
        if let Some(first) = repeats.next() {
            return repeats
                .next()
                .is_none()
                .then_some(Offer::Existing(first.id));
        }
        let bucket = match direction {
            Direction::Sent => Filter::Mine,
            Direction::Received => Filter::Waiting,
        };
        let reply = words(&message);
        let action = Action::completed(&message, &reply)?;
        let mut matches = self
            .list(bucket)
            .filter(same_source)
            .filter(|item| action.matches(item, &reply));
        let first = matches.next()?;
        matches
            .next()
            .is_none()
            .then_some(Offer::Completion(first.id))
    }
}

impl Pinkywing {
    pub fn review(&mut self) {
        let Some(msg) = &mut self.message else { return };
        if msg.pending.is_some() || msg.offer.is_some() {
            return;
        }
        let Some(direction) = msg.direction else {
            return;
        };
        msg.offer = self.inbox.offer(&msg.source.text, direction, msg.channel);
        if msg.offer.is_none() {
            self.draft_new();
        }
    }

    pub fn confirm_offer(&mut self) {
        let Some(msg) = &self.message else { return };
        let (Some(offer), Some(direction)) = (msg.offer, msg.direction) else {
            return;
        };
        if self.inbox.offer(&msg.source.text, direction, msg.channel) != Some(offer) {
            self.back_to_message();
            return;
        }
        match offer {
            Offer::Existing(id) => {
                let Some(item) = self.inbox.get(id) else {
                    return;
                };
                self.filter = item.filter();
            }
            Offer::Completion(id) => {
                self.inbox.resolve(id, &msg.source.text);
                self.react(crate::bird::Gesture::Celebrate);
                self.filter = Filter::Done;
                self.changed();
            }
        }
        self.query = TextEdit::default();
        self.expanded = Some(offer.id());
        self.message = None;
    }

    pub fn back_to_message(&mut self) {
        if let Some(msg) = &mut self.message {
            msg.offer = None;
        }
    }

    pub fn preview_reply(&mut self) {
        self.examples();
        self.message = Some(Message {
            direction: Some(Direction::Sent),
            source: TextEdit::new("I sent the updated quote with the new delivery dates."),
            ..Default::default()
        });
        self.review();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inbox::Owner;
    use Direction::*;

    #[test]
    fn needs_a_unique_open_item_in_the_right_direction_and_app() {
        let mut inbox = Inbox::examples();
        let reply = "I've sent the revised quote.";
        assert_eq!(inbox.offer(reply, Sent, None), Some(Offer::Completion(4)));
        assert_eq!(inbox.offer(reply, Received, None), None);
        assert_eq!(inbox.offer(reply, Sent, Some(Channel::Slack)), None);
        inbox.add("Send quote", "Chris", "Can you send the quote?", Owner::Me);
        assert_eq!(inbox.offer(reply, Sent, None), None);
        inbox.set_done(4, true);
        assert_eq!(inbox.offer(reply, Sent, None), Some(Offer::Completion(5)));
    }

    #[test]
    fn decline_future_partial_failed_and_wrong_deliveries() {
        let mut inbox = Inbox::examples();
        for text in [
            "I'll send the quote soon",
            "Sent the invoice",
            "Have I sent the quote?",
            "They haven't sent the quote",
            "I sent the wrong quote",
            "I approved the quote",
            "I sent the revised brochure",
            "The quote failed to send",
            "Sent the draft quote",
        ] {
            assert!(inbox.offer(text, Sent, None).is_none(), "{text}");
        }
        inbox.add(
            "Forward both",
            "",
            "Send the report and the invoice",
            Owner::Them,
        );
        assert_eq!(inbox.offer("Sent the report", Received, None), None);
        assert_eq!(
            inbox.offer("Sent the report and invoice", Received, None),
            Some(Offer::Completion(5))
        );
    }

    #[test]
    fn repeat_checks_both_app_and_direction_and_includes_done() {
        let mut inbox = Inbox::default();
        let note = "Can you send the budget?";
        inbox.add_from(
            "Send budget",
            "Pat",
            note,
            Owner::Them,
            Some(Channel::Slack),
            Some(Sent),
        );
        inbox.set_done(0, true);
        assert_eq!(
            inbox.offer("can you  send the budget?", Sent, Some(Channel::Slack)),
            Some(Offer::Existing(0))
        );
        assert!(inbox.offer(note, Received, Some(Channel::Slack)).is_none());
        assert!(inbox.offer(note, Sent, Some(Channel::WhatsApp)).is_none());
    }
}

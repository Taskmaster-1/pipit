#![forbid(unsafe_code)]

mod bird;
mod capture;
mod follow;
mod inbox;
mod links;
mod notch;
mod reminders;
mod services;
mod settings;
mod storage;
mod suggest;
mod ui;

use inbox::{Channel, Filter, Inbox, Owner};
use rune::{AppHandle, AppSpec, TextEdit};
use suggest::{Direction, Suggestion};

#[derive(Default)]
struct Message {
    source: TextEdit,
    direction: Option<Direction>,
    channel: Option<Channel>,
    problem: Option<capture::Failure>,
    offer: Option<links::Offer>,
    pending: Option<u64>,
}

#[derive(Default)]
struct Draft {
    editing: Option<usize>,
    owner_locked: bool,
    title: TextEdit,
    contact: TextEdit,
    source: TextEdit,
    owner: Owner,
    direction: Option<Direction>,
    channel: Option<Channel>,
    review: Option<&'static str>,
}

#[derive(Default)]
struct Pinkywing {
    inbox: Inbox,
    services: services::Services,
    settings_open: bool,
    intro: bool,
    preferences: settings::Preferences,
    shortcut: Option<rune::ShortcutId>,
    notice: Option<&'static str>,
    briefing: bool,
    spotlight: Option<usize>,
    details: Option<usize>,
    custom_time: TextEdit,
    query: TextEdit,
    deleted: Option<inbox::Item>,
    filter: Filter,
    expanded: Option<usize>,
    reminder_for: Option<usize>,
    timer: Option<std::sync::mpsc::Sender<Option<i64>>>,
    draft: Option<Draft>,
    example: bool,
    store: Option<storage::Store>,
    unsaved: bool,
    locked: bool,
    confirm_disable: bool,
    remove_failed: bool,
    message: Option<Message>,
    request: u64,
    capturing: Option<u64>,
    capture_blocked: bool,
    handle: Option<AppHandle<Pinkywing>>,
    overlay: Option<rune::OverlayHandle<notch::Notch>>,
}

impl Pinkywing {
    fn live() -> Self {
        let mut state = Self {
            preferences: settings::Preferences::load(),
            ..Self::default()
        };
        match storage::Store::restore() {
            Ok(Some((store, inbox))) => {
                state.store = Some(store);
                state.inbox = inbox;
                state.select(Filter::Mine);
            }
            Ok(None) => state.intro = !state.preferences.introduced,
            Err(()) => state.locked = true,
        }
        state
    }

    fn enable_storage(&mut self) {
        if self.handle.is_none() || self.example || self.locked || self.store.is_some() {
            return;
        }
        match storage::Store::enable(&self.inbox) {
            Ok(store) => {
                self.store = Some(store);
                self.finish_intro();
                self.unsaved = false;
            }
            Err(()) => self.unsaved = true,
        }
    }

    fn disable_storage(&mut self) {
        if !self.confirm_disable || self.example {
            return;
        }
        let Some(store) = &self.store else { return };
        self.remove_failed = store.remove_snapshot().is_err();
        if !self.remove_failed {
            self.store = None;
            self.confirm_disable = false;
            self.unsaved = false;
        }
    }

    fn changed(&mut self) {
        self.sync_notch();
        if !self.example
            && let Some(store) = &self.store
        {
            self.unsaved = store.save(&self.inbox).is_err();
        }
    }

    fn leave_sample(&mut self) {
        if !self.example {
            return;
        }
        self.deleted = None;
        self.query = TextEdit::default();
        self.inbox = Inbox::default();
        self.example = false;
        self.select(Filter::Mine);
        self.sync_notch();
    }

    fn examples(&mut self) {
        self.capture_blocked = false;
        self.confirm_disable = false;
        self.deleted = None;
        self.query = TextEdit::default();
        self.inbox = Inbox::examples();
        self.example = true;
        self.select(Filter::Mine);
        self.sync_notch();
    }

    fn sync_notch(&mut self) {
        let now = reminders::now();
        let alarm = self.check_alerts(now);
        if let Some(timer) = &self.timer {
            let _ = timer.send(alarm);
        }
        if let Some(handle) = &self.overlay {
            let counts = notch::Counts::at(&self.inbox, now);
            let target = self.oldest_due(now);
            let still = self.preferences.still;
            let feather = self.preferences.feather;
            handle.update(move |s, _| {
                s.set_target(target);
                s.bird.still = still;
                s.bird.feather = feather;
                if counts.due > s.counts.due {
                    s.bird.react(bird::Gesture::Due);
                }
                s.counts = counts;
            });
        }
    }

    fn select(&mut self, filter: Filter) {
        self.briefing = false;
        self.details = None;
        self.custom_time = Default::default();
        self.reminder_for = None;
        self.spotlight = None;
        self.filter = filter;
        self.expanded = self.inbox.list(filter).next().map(|item| item.id);
    }

    fn start_message(&mut self) {
        self.briefing = false;
        self.capture_blocked = false;
        self.message = Some(Message {
            direction: Some(Direction::Received),
            ..Message::default()
        });
    }

    fn preview_message(&mut self) {
        self.message = Some(Message {
            source: TextEdit::new("Could you send the revised quote by Friday?"),
            direction: Some(Direction::Received),
            ..Message::default()
        });
    }

    fn draft_new(&mut self) {
        self.back_to_message();
        let Some(msg) = &mut self.message else { return };
        if msg.pending.is_some() || msg.source.text.trim().is_empty() {
            return;
        }
        let Some(direction) = msg.direction else {
            return;
        };
        self.request += 1;
        let id = self.request;
        msg.pending = Some(id);
        let content = msg.source.text.clone();
        if let Some(handle) = self.handle.clone() {
            std::thread::spawn(move || {
                let answer = suggest::suggest(&content, direction, true);
                handle.update(move |s, _| s.receive(id, answer));
            });
        } else {
            self.receive(id, suggest::suggest(&content, direction, false));
        }
    }

    fn receive(&mut self, id: u64, answer: Option<Suggestion>) {
        if self.message.as_ref().and_then(|m| m.pending) != Some(id) {
            return;
        }
        let Some(message) = self.message.take() else {
            return;
        };
        let mut draft = Draft {
            source: message.source,
            channel: message.channel,
            direction: message.direction,
            ..Default::default()
        };
        if let Some(answer) = answer {
            draft.title = TextEdit::new(answer.title);
            draft.owner = answer.owner;
            draft.review = Some("Check the action and who owes it before saving.");
        } else {
            draft.review = Some("No clear action found. Enter one or cancel.");
        }
        self.draft = Some(draft);
    }

    fn compose(&mut self) {
        self.briefing = false;
        self.capture_blocked = false;
        self.draft = Some(Draft {
            owner: if self.filter == Filter::Waiting {
                Owner::Them
            } else {
                Owner::Me
            },
            ..Draft::default()
        });
    }

    fn edit(&mut self, id: usize) {
        let Some(i) = self.inbox.get(id) else {
            return;
        };
        self.draft = Some(Draft {
            editing: Some(id),
            owner_locked: i.reply.is_some(),
            title: TextEdit::new(i.title.clone()),
            contact: TextEdit::new(i.contact.clone()),
            source: TextEdit::new(i.source.clone()),
            owner: i.owner,
            channel: i.channel,
            direction: i.direction,
            review: Some("The original message stays with this commitment."),
        });
    }
    fn delete(&mut self, id: usize) {
        if let Some(item) = self.inbox.remove(id) {
            self.deleted = Some(item);
            self.select(self.filter);
            self.changed();
        }
    }
    fn undo_delete(&mut self) {
        if let Some(item) = self.deleted.take() {
            let (filter, id) = (item.filter(), item.id);
            self.inbox.restore_item(item);
            self.query = TextEdit::default();
            self.select(filter);
            self.expanded = Some(id);
            self.changed();
        }
    }

    fn save(&mut self) {
        let Some(d) = self.draft.as_ref() else { return };
        if let Some(id) = d.editing {
            if let Some(filter) = self
                .inbox
                .revise(id, &d.title.text, &d.contact.text, d.owner)
            {
                self.query = TextEdit::default();
                self.select(filter);
                self.expanded = Some(id);
                self.draft = None;
                self.changed();
            }
            return;
        }
        let Some(id) = self.inbox.add_from(
            &d.title.text,
            &d.contact.text,
            &d.source.text,
            d.owner,
            d.channel,
            d.direction,
        ) else {
            return;
        };
        self.query = TextEdit::default();
        self.filter = if d.owner == Owner::Me {
            Filter::Mine
        } else {
            Filter::Waiting
        };
        self.expanded = Some(id);
        self.draft = None;
        self.changed();
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args
        .windows(2)
        .any(|pair| pair[0] == "--scene" && matches!(pair[1].as_str(), "notch" | "peek" | "alert"))
    {
        return notch::preview();
    }
    let spec = AppSpec {
        min_size: Some((400.0, 480.0)),
        scenes: &[
            ("settings", Pinkywing::show_settings),
            ("dark", |s| {
                s.examples();
                s.preferences.theme = settings::Theme::Dark;
            }),
            ("welcome", |s| s.intro = true),
            ("inbox", Pinkywing::examples),
            ("new", Pinkywing::compose),
            ("message", Pinkywing::preview_message),
            ("selection", Pinkywing::preview_selection),
            ("reply", Pinkywing::preview_reply),
            ("briefing", |s| {
                s.examples();
                s.briefing = true;
            }),
            ("follow", |s| {
                s.examples();
                s.select(Filter::Waiting);
                s.details = Some(1);
            }),
            ("due", Pinkywing::preview_due),
            ("permission", Pinkywing::preview_permission),
            ("review", |s| {
                s.preview_message();
                s.review();
            }),
        ],
        ..AppSpec::new("Pinkywing", (480.0, 610.0), Pinkywing::default, ui::view)
    };
    if args.iter().any(|arg| {
        matches!(
            arg.as_str(),
            "--snap"
                | "--tree"
                | "--script"
                | "--list-scenes"
                | "--list-windows"
                | "--trace"
                | "--strip"
                | "--video"
                | "--html"
                | "--desktop"
        )
    }) {
        rune::run(spec);
    } else {
        let mut app = rune::App::new(spec);
        if args.len() == 1 || args.iter().skip(1).all(|a| a.starts_with("-psn_")) {
            app = app.init(Pinkywing::live);
        }
        notch::run(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn runtime() -> Runtime<Pinkywing> {
        let mut rt = Runtime::new(
            Pinkywing::default(),
            ui::view,
            (480.0, 610.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        rt
    }

    fn click(rt: &mut Runtime<Pinkywing>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("missing {key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn navigate_sample_and_reopen_from_done() {
        let mut rt = runtime();
        click(&mut rt, "sample");
        click(&mut rt, "Waiting");
        click(&mut rt, "done-1");
        assert_eq!(rt.state.inbox.list(Filter::Waiting).count(), 0);
        click(&mut rt, "Done");
        click(&mut rt, "done-1");
        assert_eq!(rt.state.inbox.list(Filter::Waiting).count(), 1);
    }

    #[test]
    fn message_requires_review_and_respects_sender() {
        let mut rt = runtime();
        click(&mut rt, "message");
        click(&mut rt, "sent");
        click(&mut rt, "message-body");
        rt.paste("Could you check the venue?".to_owned());
        rt.frame(0.01);
        click(&mut rt, "review");
        assert!(rt.state.inbox.is_empty());
        assert_eq!(rt.state.draft.as_ref().unwrap().owner, Owner::Them);
        click(&mut rt, "save");
        let item = rt.state.inbox.list(Filter::Waiting).next().unwrap();
        assert_eq!(item.source, "Could you check the venue?");
        assert_eq!(item.title, "Check the venue");
    }

    #[test]
    fn capture_requires_direction_and_preserves_origin_on_roundtrip() {
        let mut rt = runtime();
        rt.update(|s, _| s.preview_selection());
        rt.frame(0.01);
        assert!(rt.find("review").is_none());
        rt.state.review();
        assert!(rt.state.draft.is_none());
        click(&mut rt, "received");
        click(&mut rt, "review");
        assert!(rt.state.inbox.is_empty());
        click(&mut rt, "save");
        let serialized = serde_json::to_vec(&rt.state.inbox).unwrap();
        let inbox: Inbox = serde_json::from_slice(&serialized).unwrap();
        let item = inbox.list(Filter::Mine).next().unwrap();
        assert_eq!(item.channel, Some(Channel::Slack));
        assert!(item.source.contains("Monday"));
        let old = serde_json::to_vec(&Inbox::examples()).unwrap();
        assert!(serde_json::from_slice::<Inbox>(&old).is_ok());
    }

    #[test]
    fn preview_needs_a_click_and_reopening_removes_the_link() {
        let mut rt = runtime();
        rt.update(|s, _| s.preview_reply());
        rt.frame(0.01);
        assert!(rt.find("reply-quote").is_some());
        assert!(!rt.state.inbox.get(4).unwrap().done);
        click(&mut rt, "back");
        assert!(rt.state.inbox.get(4).unwrap().reply.is_none());
        click(&mut rt, "review");
        click(&mut rt, "confirm-offer");
        assert_eq!(rt.state.filter, Filter::Done);
        let saved = serde_json::to_vec(&rt.state.inbox).unwrap();
        let restored: Inbox = serde_json::from_slice(&saved).unwrap();
        let item = restored.get(4).unwrap();
        assert!(item.done);
        assert!(item.reply.as_ref().unwrap().contains("delivery dates"));
        click(&mut rt, "done-4");
        let item = rt.state.inbox.get(4).unwrap();
        assert!(!item.done && item.reply.is_none());
        assert!(item.source.contains("Friday"));
    }

    #[test]
    fn duplicate_can_be_viewed_or_saved_separately() {
        let mut rt = runtime();
        rt.update(|s, _| {
            s.inbox.add(
                "Review the report",
                "Ali",
                "Can you review the report?",
                Owner::Me,
            );
            s.start_message();
            s.message.as_mut().unwrap().source = TextEdit::new("Can you review the report?");
            s.review();
        });
        rt.frame(0.01);
        click(&mut rt, "confirm-offer");
        assert_eq!(rt.state.expanded, Some(0));
        assert_eq!(rt.state.inbox.list(Filter::Mine).count(), 1);
        click(&mut rt, "message");
        click(&mut rt, "message-body");
        rt.paste("Can you review the report?".to_owned());
        rt.frame(0.01);
        click(&mut rt, "review");
        click(&mut rt, "separate");
        click(&mut rt, "save");
        assert_eq!(rt.state.inbox.list(Filter::Mine).count(), 2);
    }

    #[test]
    fn snooze_persists_and_clear_removes_the_reminder() {
        let mut rt = runtime();
        rt.update(|s, _| s.preview_due());
        rt.frame(0.01);
        assert!(rt.find("due").is_some());
        click(&mut rt, "hour-4");
        assert!(rt.find("due").is_none());
        let restored: Inbox =
            serde_json::from_slice(&serde_json::to_vec(&rt.state.inbox).unwrap()).unwrap();
        let at = restored.get(4).unwrap().reminder.unwrap();
        assert!((3590..=3600).contains(&(at - reminders::now())));
        click(&mut rt, "remind-4");
        click(&mut rt, "clear-4");
        assert_eq!(rt.state.inbox.get(4).unwrap().reminder, None);
    }

    #[test]
    fn due_badge_finds_a_waiting_item_and_respects_a_draft() {
        let mut rt = runtime();
        rt.update(|s, _| {
            s.examples();
            s.inbox.set_reminder(1, Some(reminders::now() - 1));
        });
        rt.frame(0.01);
        click(&mut rt, "due");
        assert_eq!(rt.state.filter, Filter::Waiting);
        assert_eq!(rt.state.expanded, Some(1));
        click(&mut rt, "new");
        rt.state.open_due();
        assert!(rt.state.draft.is_some());
    }

    #[test]
    fn cancelled_review_cannot_overwrite_a_later_message() {
        let mut state = Pinkywing::default();
        state.preview_message();
        state.message.as_mut().unwrap().pending = Some(7);
        state.receive(6, None);
        assert!(state.draft.is_none());
        state.message = None;
        state.receive(7, None);
        assert!(state.draft.is_none());
    }

    #[test]
    fn edits_keep_original_and_undo_preserves_ids() {
        let mut rt = runtime();
        click(&mut rt, "sample");
        click(&mut rt, "edit-4");
        rt.state.draft.as_mut().unwrap().title = TextEdit::new("New title");
        click(&mut rt, "them");
        click(&mut rt, "save");
        assert_eq!(rt.state.filter, Filter::Waiting);
        assert!(rt.state.inbox.get(4).unwrap().matches("updated QUOTE"));
        click(&mut rt, "delete-4");
        assert!(rt.state.inbox.get(4).is_none());
        let new = rt.state.inbox.add("Another", "", "", Owner::Me).unwrap();
        assert!(new > 4);
        click(&mut rt, "undo-delete");
        assert!(rt.state.inbox.get(4).unwrap().matches("NEW TITLE"));
        rt.state.inbox.set_done(new, true);
        assert!(rt.state.inbox.get(new).unwrap().done);
        rt.state.delete(1);
        rt.state.leave_sample();
        assert!(rt.state.deleted.is_none());
    }

    #[test]
    fn settings_do_not_replace_a_draft_or_require_saved_messages() {
        let mut rt = runtime();
        click(&mut rt, "new");
        click(&mut rt, "settings");
        click(&mut rt, "Dark");
        click(&mut rt, "Mint");
        click(&mut rt, "still");
        click(&mut rt, "close-settings");
        assert!(rt.state.draft.is_some());
        assert_eq!(rt.state.preferences.theme, settings::Theme::Dark);
        assert!(rt.state.preferences.still);
        assert!(rt.state.store.is_none());
        let old: settings::Preferences = serde_json::from_str("{}").unwrap();
        assert!(!old.shortcut && !old.sounds);
    }

    #[test]
    fn new_item_starts_in_selected_bucket() {
        let mut s = Pinkywing::default();
        s.select(Filter::Waiting);
        s.compose();
        s.save();
        assert!(s.inbox.is_empty());
        s.draft.as_mut().unwrap().title = TextEdit::new("Check availability");
        s.save();
        assert_eq!(s.inbox.list(Filter::Waiting).count(), 1);
        assert!(s.draft.is_none());
    }
}

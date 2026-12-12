#![forbid(unsafe_code)]

mod inbox;
mod notch;
mod ui;

use inbox::{Filter, Inbox, Owner};
use rune::{AppSpec, TextEdit};

#[derive(Default)]
struct Draft {
    title: TextEdit,
    contact: TextEdit,
    source: TextEdit,
    owner: Owner,
}

#[derive(Default)]
struct Pipit {
    inbox: Inbox,
    filter: Filter,
    expanded: Option<usize>,
    draft: Option<Draft>,
    example: bool,
    overlay: Option<rune::OverlayHandle<notch::Notch>>,
}

impl Pipit {
    fn examples(&mut self) {
        self.inbox = Inbox::examples();
        self.example = true;
        self.select(Filter::Mine);
        self.sync_notch();
    }

    fn sync_notch(&self) {
        if let Some(handle) = &self.overlay {
            let counts = notch::Counts::from(&self.inbox);
            handle.update(move |s, _| s.counts = counts);
        }
    }

    fn select(&mut self, filter: Filter) {
        self.filter = filter;
        self.expanded = self.inbox.list(filter).next().map(|item| item.id);
    }

    fn compose(&mut self) {
        self.draft = Some(Draft {
            owner: if self.filter == Filter::Waiting {
                Owner::Them
            } else {
                Owner::Me
            },
            ..Draft::default()
        });
    }

    fn save(&mut self) {
        let Some(d) = self.draft.as_ref() else { return };
        let Some(id) = self
            .inbox
            .add(&d.title.text, &d.contact.text, &d.source.text, d.owner)
        else {
            return;
        };
        self.filter = if d.owner == Owner::Me {
            Filter::Mine
        } else {
            Filter::Waiting
        };
        self.expanded = Some(id);
        self.draft = None;
        self.sync_notch();
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args
        .windows(2)
        .any(|pair| pair[0] == "--scene" && matches!(pair[1].as_str(), "notch" | "peek"))
    {
        return notch::preview();
    }
    let spec = AppSpec {
        min_size: Some((400.0, 480.0)),
        scenes: &[("inbox", Pipit::examples), ("new", Pipit::compose)],
        ..AppSpec::new("Pipit", (480.0, 610.0), Pipit::default, ui::view)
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
        notch::run(rune::App::new(spec));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn runtime() -> Runtime<Pipit> {
        let mut rt = Runtime::new(
            Pipit::default(),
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

    fn click(rt: &mut Runtime<Pipit>, key: &str) {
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
    fn new_item_starts_in_selected_bucket() {
        let mut s = Pipit::default();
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

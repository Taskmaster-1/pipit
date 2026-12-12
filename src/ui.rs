use crate::inbox::{Filter, Item, Owner};
use crate::{Draft, Pipit};
use rune::{
    Color, Cx, El, Icon, ScrollSpec, Spring, TextEdit, TextStyle, Transition, col, el, icon, row,
    text, text_input,
};

const INK: &str = "#172E2A";
const FOREST: &str = "#116950";
const SOFT: &str = "#5F7069";
const LINE: &str = "#E2E5DE";
const PAPER: &str = "#F6F7F2";
const WHITE: &str = "#FFFFFF";
const SPRING: Spring = Spring::new(0.29, 0.08);
pub(crate) static BIRD: Icon = Icon {
    name: "pipit",
    view: 32.0,
    body: r#"<path fill="currentColor" fill-rule="evenodd" d="M2 10 14 14C14 4 25 2 27 11L31 13 27 15Q23 29 7 25L11 21Q5 18 2 10ZM21 10A1.45 1.45 0 1 0 23.9 10A1.45 1.45 0 1 0 21 10M10 16Q15 24 21 18Q17 20 10 16Z"/>"#,
};
static ARROW: Icon = Icon {
    name: "expand",
    view: 20.0,
    body: r#"<path d="M5 8l5 5 5-5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub(crate) fn c(code: &str) -> Color {
    rune::color::hex(code).unwrap()
}
pub(crate) fn copy(value: impl Into<String>, size: f32, weight: f32, color: &str) -> El {
    text(value.into())
        .font(TextStyle::new(size, weight))
        .color(c(color))
}

fn button(key: &str, name: &str, primary: bool, action: impl Fn(&mut Pipit) + 'static) -> El {
    let (bg, fg, hover) = if primary {
        (FOREST, WHITE, "#09523F")
    } else {
        (PAPER, INK, LINE)
    };
    row()
        .key(key.to_string())
        .role("button")
        .label(name.to_string())
        .focusable(true)
        .h(32.0)
        .px(13.0)
        .radius(10.0)
        .center()
        .fill(c(bg))
        .hover(c(hover))
        .press_scale(0.96)
        .on_press(action)
        .child(copy(name, 13.0, 580.0, fg))
}

fn heading(s: &Pipit) -> El {
    let mark = el()
        .size(34.0, 34.0)
        .radius(12.0)
        .fill(c(INK))
        .center()
        .child(icon(&BIRD, 26.0).color(c("#C3F3A5")));
    let mut header = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(mark)
        .child(copy("Pipit", 21.0, 700.0, INK).grow(1.0));
    if s.draft.is_none() {
        header = header.child(button("new", "+  New", true, Pipit::compose));
    }
    header
}

fn filters(s: &Pipit) -> El {
    let mut tabs = row()
        .key("filters")
        .w_full()
        .gap(3.0)
        .padding(4.0)
        .radius(13.0)
        .fill(c("#E9ECE5"));
    for f in Filter::ALL {
        let selected = f == s.filter;
        let label = format!("{}   {}", f.name(), s.inbox.list(f).count());
        let tab = row()
            .key(f.name())
            .role("button")
            .label(label.clone())
            .focusable(true)
            .grow(1.0)
            .h(33.0)
            .radius(10.0)
            .center()
            .fill(if selected {
                Color::WHITE
            } else {
                Color::TRANSPARENT
            })
            .hover(c(WHITE).alpha(0.56))
            .motion(SPRING)
            .on_press(move |s: &mut Pipit| s.select(f))
            .child(copy(
                label,
                13.0,
                600.0,
                if selected { FOREST } else { SOFT },
            ));
        tabs = tabs.child(tab);
    }
    tabs
}

fn item_view(item: &Item, open: bool) -> El {
    let id = item.id;
    let done = item.done;
    let who = if item.contact.is_empty() {
        "Personal"
    } else {
        &item.contact
    };
    let initials: String = who
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect();
    let tint = ["#E3E3FF", "#FBE4D3", "#DDF1E4", "#F5E7AA", "#CFEBF4"][id % 5];
    let avatar = el()
        .size(36.0, 36.0)
        .radius(18.0)
        .center()
        .fill(c(tint))
        .child(copy(initials.to_uppercase(), 12.0, 650.0, INK).truncate());
    let toggle = row()
        .key(format!("expand-{id}"))
        .role("button")
        .label(item.title.clone())
        .focusable(true)
        .center_y()
        .w_full()
        .gap(12.0)
        .padding(15.0)
        .radius(15.0)
        .hover(c(PAPER))
        .on_press(move |s: &mut Pipit| s.expanded = (!open).then_some(id))
        .child(avatar)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(4.0)
                .child(copy(who, 12.0, 520.0, SOFT).truncate())
                .child(
                    copy(&item.title, 15.0, 620.0, INK)
                        .wrap()
                        .max_lines(if open { 12 } else { 2 }),
                ),
        )
        .child(
            icon(&ARROW, 18.0)
                .color(c(SOFT))
                .rotate(if open { std::f32::consts::PI } else { 0.0 })
                .motion(SPRING),
        );
    let mut card = col()
        .key(format!("item-{id}"))
        .w_full()
        .radius(16.0)
        .fill(Color::WHITE)
        .border(1.0, c(if open { "#A8C7B8" } else { LINE }))
        .motion(SPRING)
        .transition(Transition::opacity())
        .child(toggle);
    if open {
        let mut body = col()
            .key("details")
            .w_full()
            .px(16.0)
            .pb(14.0)
            .gap(12.0)
            .transition(Transition::opacity());
        if !item.source.is_empty() {
            body = body.child(
                col()
                    .w_full()
                    .fill(c(PAPER))
                    .radius(10.0)
                    .padding(12.0)
                    .gap(5.0)
                    .child(copy("Original message", 11.5, 600.0, FOREST))
                    .child(copy(format!("“{}”", item.source), 13.5, 420.0, INK).wrap()),
            );
        }
        let action = button(
            &format!("done-{id}"),
            if done { "Reopen" } else { "Mark done" },
            true,
            move |s| {
                s.inbox.set_done(id, !done);
                s.sync_notch();
                s.expanded = None;
            },
        );
        body = body.child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(copy(
                    if item.owner == Owner::Me {
                        "Your turn"
                    } else {
                        "Their turn"
                    },
                    12.0,
                    520.0,
                    SOFT,
                ))
                .child(action),
        );
        card = card.child(body);
    }
    card
}

fn list(s: &Pipit) -> El {
    let mut items = s.inbox.list(s.filter).peekable();
    if items.peek().is_none() {
        let (title, hint) = match s.filter {
            Filter::Mine => (
                "Nothing on your plate",
                "Save a promise and the message it came from.",
            ),
            Filter::Waiting => (
                "No replies pending",
                "Track what someone agreed to send you.",
            ),
            Filter::Done => (
                "No completed items yet",
                "Mark a commitment done to move it here.",
            ),
        };
        let mut empty = col()
            .key("empty")
            .center()
            .grow(1.0)
            .gap(10.0)
            .child(icon(&BIRD, 58.0).color(c(FOREST)))
            .child(copy(title, 20.0, 630.0, INK))
            .child(copy(hint, 13.0, 450.0, SOFT).wrap());
        if s.inbox.is_empty() {
            empty = empty.child(button(
                "sample",
                "Explore a sample inbox",
                true,
                Pipit::examples,
            ));
        }
        return empty;
    }
    let mut list = col()
        .key(format!("list-{}", s.filter.name()))
        .w_full()
        .gap(10.0);
    for item in items {
        list = list.child(item_view(item, s.expanded == Some(item.id)));
    }
    list.scroll(ScrollSpec::default())
        .min_h(0.0)
        .shrink()
        .grow(1.0)
}

fn field(
    key: &'static str,
    title: &'static str,
    hint: &str,
    edit: &TextEdit,
    bind: impl Fn(&mut Draft) -> &mut TextEdit + 'static,
) -> El {
    col().gap(6.0).child(copy(title, 12.5, 600.0, INK)).child(
        row()
            .center_y()
            .w_full()
            .h(42.0)
            .px(12.0)
            .radius(10.0)
            .fill(Color::WHITE)
            .border(1.0, c(LINE))
            .child(
                text_input(edit, TextStyle::new(14.0, 420.0))
                    .key(key)
                    .label(title)
                    .grow(1.0)
                    .single_line()
                    .color(c(INK))
                    .placeholder(hint.to_string(), c(SOFT))
                    .on_edit(move |s: &mut Pipit| bind(s.draft.as_mut().unwrap()))
                    .on_submit(|s: &mut Pipit, _| s.save()),
            ),
    )
}

fn form(d: &Draft) -> El {
    let owners = row()
        .gap(8.0)
        .child(button("me", "I owe", d.owner == Owner::Me, |s| {
            s.draft.as_mut().unwrap().owner = Owner::Me
        }))
        .child(button("them", "Waiting", d.owner == Owner::Them, |s| {
            s.draft.as_mut().unwrap().owner = Owner::Them
        }));
    let mut actions = row()
        .gap(8.0)
        .child(button("cancel", "Cancel", false, |s| s.draft = None));
    if !d.title.text.trim().is_empty() {
        actions = actions.child(button("save", "Save commitment", true, Pipit::save));
    }
    col()
        .key("editor")
        .gap(18.0)
        .w_full()
        .child(owners)
        .child(field(
            "title",
            "Commitment",
            "Send the revised proposal",
            &d.title,
            |d| &mut d.title,
        ))
        .child(field(
            "contact",
            "Person (optional)",
            "Noor Ali",
            &d.contact,
            |d| &mut d.contact,
        ))
        .child(field(
            "source",
            "Original message (optional)",
            "Paste the sentence here",
            &d.source,
            |d| &mut d.source,
        ))
        .child(actions)
        .scroll(ScrollSpec::default())
        .min_h(0.0)
        .shrink()
        .grow(1.0)
}

pub fn view(s: &Pipit, _: &mut Cx<Pipit>) -> El {
    let page = col()
        .w_full()
        .h_full()
        .fill(c(PAPER))
        .padding(23.0)
        .gap(17.0)
        .child(heading(s))
        .child(
            text(if s.draft.is_some() {
                "New commitment"
            } else {
                "Commitments"
            })
            .font(TextStyle::new(28.0, 680.0).tracking(-0.9))
            .color(c(INK)),
        );
    let page = if let Some(draft) = &s.draft {
        page.child(form(draft))
    } else {
        page.child(filters(s)).child(list(s))
    };
    page.child(copy(
        if s.example {
            "Sample inbox   ·   Changes last until you quit"
        } else {
            "On this Mac   ·   Changes last until you quit"
        },
        12.0,
        450.0,
        SOFT,
    ))
}

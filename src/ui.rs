use crate::inbox::{Channel, Filter, Item, Owner};
use crate::links::Offer;
use crate::reminders::{self, When};
use crate::{Draft, Message, Pinkywing, suggest::Direction};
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

// Rune builds a complete view synchronously. Scope the semantic palette to
// that view, so the separate notch always retains its black background.
thread_local! {static DARK:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
const SURFACE: &str = "#FFFFFF";
const ON_PRIMARY: &str = "#FEFFFF";
pub(crate) fn c(code: &str) -> Color {
    let code = if DARK.get() {
        match code {
            INK => "#F1F7F4",
            FOREST => "#93E0BE",
            SOFT => "#B9C9C0",
            LINE => "#394E47",
            PAPER => "#10221F",
            SURFACE => "#1C322D",
            ON_PRIMARY => "#10221F",
            "#09523F" => "#77C5A3",
            "#E9ECE5" | "#E6EAE2" => "#223B36",
            "#E6F4E9" => "#244A3F",
            "#935918" | "#924130" => "#FFCE90",
            "#F5EAD9" => "#463621",
            "#A8C7B8" => "#457363",
            other => other,
        }
    } else {
        code
    };
    rune::color::hex(code).unwrap()
}
pub(crate) fn copy(value: impl Into<String>, size: f32, weight: f32, color: &str) -> El {
    text(value.into())
        .font(TextStyle::new(size, weight))
        .color(c(color))
}

fn button(key: &str, name: &str, primary: bool, action: impl Fn(&mut Pinkywing) + 'static) -> El {
    let (bg, fg, hover) = if primary {
        (FOREST, ON_PRIMARY, "#09523F")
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

fn heading(s: &Pinkywing) -> El {
    let mark = el()
        .size(34.0, 34.0)
        .radius(12.0)
        .key("settings")
        .role("button")
        .label("Settings")
        .focusable(true)
        .on_press(Pinkywing::show_settings)
        .fill(c("#163A33"))
        .center()
        .child(icon(&BIRD, 26.0).color(c(s.preferences.feather.color())));
    let mut header = row()
        .w_full()
        .gap(10.0)
        .center_y()
        .child(mark)
        .child(copy("Pinkywing", 19.5, 700.0, INK).grow(1.0));
    if s.draft.is_none() && s.message.is_none() {
        header = header
            .child(button("new", "+ New", false, Pinkywing::compose))
            .child(button(
                "message",
                "From message",
                true,
                Pinkywing::start_message,
            ));
    }
    header
}

fn filters(s: &Pinkywing) -> El {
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
                c(SURFACE)
            } else {
                Color::TRANSPARENT
            })
            .hover(c(WHITE).alpha(0.56))
            .motion(SPRING)
            .on_press(move |s: &mut Pinkywing| s.select(f))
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

fn reminder_choices(item: &Item, custom: &TextEdit) -> El {
    let id = item.id;
    let now = chrono::Local::now();
    let mut choices = row()
        .gap(5.0)
        .child(button(
            &format!("hour-{id}"),
            "In 1 hour",
            false,
            move |s| s.remind(id, Some(When::Hour)),
        ))
        .child(button(
            &format!("morning-{id}"),
            "Tomorrow 9 AM",
            false,
            move |s| s.remind(id, Some(When::Tomorrow)),
        ));
    if item.reminder.is_some() {
        choices = choices.child(button(&format!("clear-{id}"), "Clear", false, move |s| {
            s.remind(id, None)
        }));
    }
    let mut menu = col().key(format!("choices-{id}")).gap(7.0).child(choices);
    if let Some(hint) = When::weekday_hint(item, now)
        && let Some(at) = hint.at(now)
        && item.reminder.is_none()
    {
        menu = menu.child(row().child(button(
            &format!("hint-{id}"),
            &format!("By {}  ↗", reminders::label(at)),
            false,
            move |s| s.remind(id, Some(hint)),
        )));
    }
    menu.child(
        row()
            .gap(6.0)
            .center_y()
            .w_full()
            .child(
                row()
                    .radius(9.0)
                    .fill(c(PAPER))
                    .h(36.0)
                    .center_y()
                    .px(8.0)
                    .grow(1.0)
                    .child(
                        text_input(custom, TextStyle::new(13.0, 450.0))
                            .key("custom-date")
                            .label("Local date and time")
                            .single_line()
                            .grow(1.0)
                            .color(c(INK))
                            .placeholder("YYYY-MM-DD HH:MM", c(SOFT))
                            .on_edit(|s: &mut Pinkywing| &mut s.custom_time)
                            .on_submit(move |s: &mut Pinkywing, _| s.custom_reminder(id)),
                    ),
            )
            .child(button("set-date", "Set time", true, move |s| {
                s.custom_reminder(id)
            })),
    )
}

fn item_view(s: &Pinkywing, item: &Item, open: bool, choosing: bool, now: i64) -> El {
    let id = item.id;
    let done = item.done;
    let who = if item.contact.is_empty() {
        "Personal"
    } else {
        &item.contact
    };
    let due = item.reminder.is_some_and(|at| at <= now);
    let caption = match item.reminder {
        Some(_) if due => format!("{who}   ·   Reminder due"),
        Some(at) => format!("{who}   ·   {}", reminders::label(at)),
        None => who.to_string(),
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
        .child(copy(initials.to_uppercase(), 12.0, 650.0, "#15342C").truncate());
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
        .on_press(move |s: &mut Pinkywing| {
            s.expanded = (!open).then_some(id);
            s.reminder_for = None;
        })
        .child(avatar)
        .child(
            col()
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(4.0)
                .child(copy(caption, 12.0, 520.0, if due { "#935918" } else { SOFT }).truncate())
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
        .fill(c(SURFACE))
        .border(
            1.0,
            c(if due {
                "#EDBF69"
            } else if open {
                "#A8C7B8"
            } else {
                LINE
            }),
        )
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
                    .child(copy(Channel::caption(item.channel), 11.5, 600.0, FOREST))
                    .child(copy(format!("“{}”", item.source), 13.5, 420.0, INK).wrap()),
            );
        }
        if let Some(reply) = &item.reply {
            body = body.child(
                col()
                    .w_full()
                    .gap(5.0)
                    .radius(10.0)
                    .padding(12.0)
                    .fill(c("#E6F4E9"))
                    .child(copy(
                        if item.owner == Owner::Me {
                            "Your reply"
                        } else {
                            "Their reply"
                        },
                        11.5,
                        600.0,
                        FOREST,
                    ))
                    .child(copy(format!("“{reply}”"), 13.5, 420.0, INK).wrap()),
            );
        }
        let action = button(
            &format!("done-{id}"),
            if done { "Reopen" } else { "Mark done" },
            true,
            move |s| {
                s.inbox.set_done(id, !done);
                if !done {
                    s.react(crate::bird::Gesture::Celebrate);
                }
                s.changed();
                s.expanded = None;
            },
        );
        let reminder = if done {
            copy("Completed", 12.0, 520.0, SOFT)
        } else {
            let title = if choosing {
                "Hide options"
            } else if due {
                "Snooze"
            } else if item.reminder.is_some() {
                "Change reminder"
            } else {
                "Remind me"
            };
            button(&format!("remind-{id}"), title, false, move |s| {
                s.custom_time = Default::default();
                s.reminder_for = (!choosing).then_some(id);
            })
        };
        body = body.child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(reminder)
                .child(action),
        );
        if choosing && !done {
            body = body.child(reminder_choices(item, &s.custom_time));
        }
        body = body.child(
            row()
                .gap(6.0)
                .child(button(
                    &format!("follow-{id}"),
                    if s.details == Some(id) {
                        "Less"
                    } else {
                        "More"
                    },
                    false,
                    move |s| {
                        s.details = if s.details == Some(id) {
                            None
                        } else {
                            Some(id)
                        }
                    },
                ))
                .child(button(&format!("edit-{id}"), "Edit", false, move |s| {
                    s.edit(id)
                }))
                .child(button(&format!("delete-{id}"), "Delete", false, move |s| {
                    s.delete(id)
                })),
        );
        if s.details == Some(id) {
            if !item.done {
                let heading = if item.needs_follow_up(now) {
                    "Follow-up suggested"
                } else {
                    "Suggested reply"
                };
                body = body.child(
                    col()
                        .gap(7.0)
                        .padding(12.0)
                        .radius(12.0)
                        .fill(c(PAPER))
                        .child(copy(heading, 12.5, 620.0, FOREST))
                        .child(copy(item.suggested_reply(), 13.5, 440.0, INK).wrap())
                        .child(
                            row().child(button("copy-reply", "Copy draft", true, move |s| {
                                s.copy_reply(id)
                            })),
                        ),
                );
            }
            if !item.done {
                use crate::services::Export;
                body = body
                    .child(
                        copy(
                            "Export the title and time, or open a draft in Mail.",
                            12.5,
                            490.0,
                            SOFT,
                        )
                        .wrap(),
                    )
                    .child(
                        row()
                            .gap(5.0)
                            .child(button("event", "Calendar", false, move |s| {
                                s.export(id, Export::Event)
                            }))
                            .child(button("reminders", "Reminders", false, move |s| {
                                s.export(id, Export::Reminder)
                            }))
                            .child(button("mail", "Email", false, move |s| {
                                s.export(id, Export::Mail)
                            })),
                    );
            }
            let related = s.inbox.related(item).take(3).collect::<Vec<_>>();
            if !related.is_empty() {
                body = body.child(copy("Same name and source", 12.5, 600.0, SOFT));
                for i in related {
                    body = body.child(
                        copy(
                            format!("{}  ·  {}", i.filter().name(), i.title),
                            13.0,
                            480.0,
                            INK,
                        )
                        .wrap(),
                    );
                }
            }
        }
        card = card.child(body);
    }
    card
}

fn list(s: &Pinkywing) -> El {
    let now = reminders::now();
    let mut items: Vec<_> = s
        .inbox
        .list(s.filter)
        .filter(|i| i.matches(&s.query.text))
        .collect();
    if items.is_empty() {
        if !s.query.text.trim().is_empty() {
            return col()
                .center()
                .grow(1.0)
                .gap(10.0)
                .child(copy("No matches in this list", 17.0, 600.0, INK))
                .child(button("reset-query", "Clear search", false, |s| {
                    s.query = TextEdit::default()
                }));
        }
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
                Pinkywing::examples,
            ));
        }
        return empty;
    }
    items.sort_by_key(|item| match item.reminder {
        Some(at) if at <= now => (at, item.id),
        _ => (i64::MAX, 0),
    });
    if let Some(id) = s.spotlight {
        items.sort_by_key(|i| i.id != id);
    }
    let mut list = col()
        .key(format!("list-{}-{}", s.filter.name(), items[0].id))
        .w_full()
        .gap(10.0);
    for item in items {
        list = list.child(item_view(
            s,
            item,
            s.expanded == Some(item.id),
            s.reminder_for == Some(item.id),
            now,
        ));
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
            .fill(c(SURFACE))
            .border(1.0, c(LINE))
            .child(
                text_input(edit, TextStyle::new(14.0, 420.0))
                    .key(key)
                    .label(title)
                    .grow(1.0)
                    .single_line()
                    .color(c(INK))
                    .placeholder(hint.to_string(), c(SOFT))
                    .on_edit(move |s: &mut Pinkywing| bind(s.draft.as_mut().unwrap()))
                    .on_submit(|s: &mut Pinkywing, _| s.save()),
            ),
    )
}

fn offer_view(item: &Item, message: &Message, offer: Offer) -> El {
    let completion = matches!(offer, Offer::Completion(_));
    let who = if item.contact.is_empty() {
        "Personal"
    } else {
        &item.contact
    };
    let context = format!("{}   ·   {}", who, item.filter().name());
    let mut card = col()
        .key("linked-item")
        .w_full()
        .gap(10.0)
        .radius(16.0)
        .padding(16.0)
        .border(1.0, c(LINE))
        .fill(c(SURFACE))
        .child(copy(context, 12.5, 600.0, FOREST).wrap())
        .child(copy(&item.title, 17.0, 660.0, INK).wrap());
    if !item.source.is_empty() {
        card = card.child(
            col()
                .gap(5.0)
                .fill(c(PAPER))
                .padding(12.0)
                .radius(10.0)
                .child(copy(Channel::caption(item.channel), 12.0, 580.0, SOFT))
                .child(copy(format!("“{}”", item.source), 14.0, 440.0, INK).wrap()),
        );
    }
    let (prompt, action) = if completion {
        let sender = if message.direction == Some(Direction::Sent) {
            "You sent"
        } else {
            "You received"
        };
        card = card.child(
            col()
                .key("reply-quote")
                .gap(5.0)
                .fill(c("#E6F4E9"))
                .padding(12.0)
                .radius(10.0)
                .child(copy(sender, 12.0, 600.0, FOREST))
                .child(copy(format!("“{}”", message.source.text), 14.0, 450.0, INK).wrap()),
        );
        (
            "Check the person and what was delivered. Marking this done saves both messages together.",
            "Mark done",
        )
    } else {
        (
            "This message matches a saved commitment. Open it or create a separate one.",
            "Open existing",
        )
    };
    col()
        .gap(14.0)
        .w_full()
        .child(
            col()
                .w_full()
                .gap(14.0)
                .child(card)
                .child(copy(prompt, 13.0, 460.0, SOFT).wrap())
                .scroll(ScrollSpec::default())
                .min_h(0.0)
                .shrink(),
        )
        .child(
            row()
                .gap(4.0)
                .child(button("back", "Back", false, Pinkywing::back_to_message))
                .child(button(
                    "separate",
                    "Create new",
                    false,
                    Pinkywing::draft_new,
                ))
                .child(button(
                    "confirm-offer",
                    action,
                    true,
                    Pinkywing::confirm_offer,
                )),
        )
        .min_h(0.0)
        .shrink()
        .grow(1.0)
}

fn message_form(m: &Message) -> El {
    let mut body = col().key("intake").w_full().gap(16.0);
    if m.pending.is_some() {
        body = body.child(copy(
            "Checking this message on your Mac…",
            14.0,
            500.0,
            FOREST,
        ));
    } else {
        let direction = row()
            .self_start()
            .padding(4.0)
            .radius(14.0)
            .fill(c("#E6EAE2"))
            .gap(4.0)
            .child(button(
                "received",
                "I received it",
                m.direction == Some(Direction::Received),
                |s| {
                    s.message.as_mut().unwrap().direction = Some(Direction::Received);
                },
            ))
            .child(button(
                "sent",
                "I sent it",
                m.direction == Some(Direction::Sent),
                |s| {
                    s.message.as_mut().unwrap().direction = Some(Direction::Sent);
                },
            ));
        if let Some(problem) = m.problem {
            let mut help = col()
                .gap(8.0)
                .padding(12.0)
                .fill(c("#F5EAD9"))
                .radius(12.0)
                .child(copy(problem.hint(), 13.0, 510.0, INK).wrap());
            if problem == crate::capture::Failure::Permission {
                help = help.child(row().child(button(
                    "permission",
                    "Request access…",
                    false,
                    Pinkywing::request_permission,
                )));
            }
            body = body.child(help);
        }
        if let Some(channel) = m.channel {
            let quote = col()
                .key("captured-text")
                .w_full()
                .padding(16.0)
                .gap(9.0)
                .fill(c(SURFACE))
                .radius(14.0)
                .border(1.0, c(LINE))
                .child(copy(
                    format!("Selected in {}", channel.label()),
                    12.5,
                    640.0,
                    FOREST,
                ))
                .child(copy(&m.source.text, 16.0, 470.0, INK).wrap());
            body = body
                .child(quote)
                .child(copy("Who sent this message?", 13.0, 580.0, INK))
                .child(direction)
                .child(
                    copy(
                        "You can edit the suggested action before saving.",
                        13.0,
                        450.0,
                        SOFT,
                    )
                    .wrap(),
                );
        } else {
            body = body.child(direction).child(
                col()
                    .gap(7.0)
                    .child(copy("Original message", 12.5, 600.0, INK))
                    .child(
                        col()
                            .w_full()
                            .h(128.0)
                            .padding(14.0)
                            .fill(c(SURFACE))
                            .radius(12.0)
                            .border(1.0, c(LINE))
                            .child(
                                text_input(&m.source, TextStyle::new(15.0, 420.0))
                                    .key("message-body")
                                    .label("Original message")
                                    .w_full()
                                    .grow(1.0)
                                    .color(c(INK))
                                    .placeholder("Paste one message here", c(SOFT))
                                    .on_edit(|s: &mut Pinkywing| {
                                        &mut s.message.as_mut().unwrap().source
                                    })
                                    .on_submit(|s: &mut Pinkywing, _| s.review()),
                            ),
                    ),
            );
            if m.problem.is_none() {
                body = body.child(copy("Or highlight a message in Slack, WhatsApp or Apple Mail, then choose Use selected message from the menu bar bird.", 13.0, 450.0, SOFT).wrap());
            }
        }
    }
    let mut buttons = row()
        .gap(8.0)
        .child(button("dismiss", "Cancel", false, |s| s.message = None));
    if m.pending.is_none() && m.direction.is_some() && !m.source.text.trim().is_empty() {
        buttons = buttons.child(button(
            "review",
            "Review suggestion",
            true,
            Pinkywing::review,
        ));
    }
    body.child(buttons)
        .scroll(ScrollSpec::default())
        .min_h(0.0)
        .shrink()
        .grow(1.0)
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
        actions = actions.child(button("save", "Save commitment", true, Pinkywing::save));
    }
    let mut editor = col().key("editor").gap(14.0).w_full();
    if let Some(review) = d.review {
        editor = editor.child(copy(review, 13.0, 510.0, FOREST).wrap());
    }
    editor
        .child(if d.owner_locked {
            copy("Reopen before changing who owes this.", 13.0, 500.0, SOFT)
        } else {
            owners
        })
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
        .child(if d.review.is_some() {
            col()
                .gap(6.0)
                .child(copy(Channel::caption(d.channel), 12.5, 600.0, INK))
                .child(copy(&d.source.text, 13.5, 450.0, SOFT).wrap())
        } else {
            field(
                "source",
                "Original message (optional)",
                "Paste the sentence here",
                &d.source,
                |d| &mut d.source,
            )
        })
        .child(actions)
        .scroll(ScrollSpec::default())
        .min_h(0.0)
        .shrink()
        .grow(1.0)
}

fn briefing(s: &Pinkywing) -> El {
    use chrono::Timelike;
    let now = reminders::now();
    let mut list = col().gap(11.0).w_full();
    let title = if chrono::Local::now().hour() < 17 {
        "Morning briefing"
    } else {
        "Evening summary"
    };
    list = list.child(copy(title, 25.0, 690.0, INK)).child(copy(
        format!(
            "{} due   ·   {} waiting   ·   {} finished today",
            s.inbox.due(now).count(),
            s.inbox.list(Filter::Waiting).count(),
            s.inbox.completed_today()
        ),
        14.0,
        550.0,
        FOREST,
    ));
    let mut items: Vec<_> = [Filter::Mine, Filter::Waiting]
        .into_iter()
        .flat_map(|f| s.inbox.list(f))
        .collect();
    items.sort_by_key(|i| {
        (
            !i.reminder.is_some_and(|t| t <= now),
            !i.needs_follow_up(now),
            i.reminder.unwrap_or(i64::MAX),
        )
    });
    if items.is_empty() {
        list = list.child(copy("No open commitments.", 14.0, 460.0, SOFT));
    }
    for i in items {
        let id = i.id;
        let filter = i.filter();
        let caption = if i.needs_follow_up(now) {
            "Follow up"
        } else if i.reminder.is_some_and(|t| t <= now) {
            "Due"
        } else {
            filter.name()
        };
        list = list.child(
            col()
                .key(format!("brief-{id}"))
                .gap(6.0)
                .radius(14.0)
                .padding(14.0)
                .fill(c(SURFACE))
                .hover(c(LINE))
                .role("button")
                .focusable(true)
                .label(i.title.clone())
                .on_press(move |s: &mut Pinkywing| {
                    s.query = Default::default();
                    s.select(filter);
                    s.expanded = Some(id);
                    s.spotlight = Some(id);
                    s.details = Some(id);
                })
                .child(copy(
                    format!("{}  {}", caption, i.contact),
                    12.5,
                    600.0,
                    FOREST,
                ))
                .child(copy(&i.title, 15.0, 600.0, INK).wrap()),
        );
    }
    list.scroll(ScrollSpec::default())
        .min_h(0.0)
        .shrink()
        .grow(1.0)
}

pub fn view(s: &Pinkywing, cx: &mut Cx<Pinkywing>) -> El {
    use crate::settings::Theme;
    let previous = DARK.replace(match s.preferences.theme {
        Theme::System => cx.system_dark(),
        Theme::Light => false,
        Theme::Dark => true,
    });
    cx.reduced_motion(s.preferences.still);
    let page = if s.settings_open {
        preferences(s)
    } else if s.intro && s.draft.is_none() && s.message.is_none() && !s.example {
        welcome(s)
    } else {
        inbox_page(s)
    };
    DARK.set(previous);
    page
}

fn option(key: &str, label: &str, on: bool, change: impl Fn(&mut Pinkywing) + 'static) -> El {
    row()
        .center_y()
        .w_full()
        .gap(6.0)
        .child(copy(label, 14.0, 540.0, INK).grow(1.0).wrap().shrink())
        .child(button(key, if on { "On" } else { "Off" }, on, change).label(label.to_owned()))
}

fn preferences(s: &Pinkywing) -> El {
    use crate::bird::Feather;
    use crate::settings::Theme;
    let prefs = &s.preferences;
    let mut themes = row().gap(5.0);
    for (name, theme) in [
        ("System", Theme::System),
        ("Light", Theme::Light),
        ("Dark", Theme::Dark),
    ] {
        themes = themes.child(button(name, name, prefs.theme == theme, move |s| {
            s.preferences.theme = theme;
            s.save_preferences();
        }));
    }
    let mut colors = row().gap(5.0);
    for (name, color) in [
        ("Rose", Feather::Rose),
        ("Mint", Feather::Mint),
        ("Gold", Feather::Gold),
    ] {
        colors = colors.child(button(name, name, prefs.feather == color, move |s| {
            s.preferences.feather = color;
            s.save_preferences();
            s.sync_notch();
        }));
    }
    let group = |name: &str| {
        col()
            .w_full()
            .padding(14.0)
            .gap(11.0)
            .radius(15.0)
            .fill(c(SURFACE))
            .child(copy(name, 13.0, 640.0, FOREST))
    };
    let appearance = group("Appearance")
        .child(themes)
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(
                    el().size(37.0, 37.0)
                        .radius(12.0)
                        .fill(c("#163A33"))
                        .center()
                        .child(icon(&BIRD, 28.0).color(c(prefs.feather.color()))),
                )
                .child(colors),
        )
        .child(option("still", "Reduce motion", prefs.still, |s| {
            s.preferences.still = !s.preferences.still;
            s.save_preferences();
            s.sync_notch();
        }))
        .child(option(
            "sounds",
            "Capture and completion sounds",
            prefs.sounds,
            |s| {
                s.preferences.sounds = !s.preferences.sounds;
                s.save_preferences();
            },
        ));
    let controls = group("On your Mac")
        .child(option(
            "focus",
            "Focus mode",
            prefs.focus,
            Pinkywing::toggle_focus,
        ))
        .child(option(
            "quick",
            "Capture selection with ⌥ Space",
            s.shortcut.is_some(),
            Pinkywing::toggle_shortcut,
        ));
    let mut controls = controls
        .child(option(
            "login",
            "Launch at login",
            s.services.login,
            Pinkywing::toggle_login,
        ))
        .child(option(
            "notifications",
            "Reminder notifications",
            prefs.notifications,
            Pinkywing::toggle_notifications,
        ));
    if prefs.notifications {
        controls = controls.child(option(
            "digests",
            "Briefings at 9 AM and 5 PM",
            prefs.briefings,
            |s| {
                s.preferences.briefings = !s.preferences.briefings;
                s.save_preferences();
                s.sync_notch();
            },
        ));
    }
    let body = col()
        .w_full()
        .gap(13.0)
        .child(appearance)
        .child(controls)
        .child(
            copy(
                "Focus mode hides the notch and quiets Pinkywing. Reminders keep running.",
                13.0,
                450.0,
                SOFT,
            )
            .wrap(),
        );
    let page = col()
        .w_full()
        .h_full()
        .padding(22.0)
        .gap(14.0)
        .fill(c(PAPER))
        .child(
            row()
                .w_full()
                .center_y()
                .child(copy("Settings", 26.0, 680.0, INK).grow(1.0))
                .child(button("close-settings", "Done", true, |s| {
                    s.settings_open = false
                })),
        )
        .child(
            body.scroll(ScrollSpec::default())
                .min_h(0.0)
                .shrink()
                .grow(1.0),
        );
    notice(s, page)
}

fn welcome(s: &Pinkywing) -> El {
    let page=col().w_full().h_full().fill(c(PAPER)).padding(28.0).gap(16.0)
        .child(col().w_full().gap(17.0)
        .child(el().size(68.0,68.0).radius(21.0).fill(c("#163A33")).center().child(icon(&BIRD,51.0).color(c(s.preferences.feather.color()))))
        .child(copy("Hello, I’m Pinkywing.",28.0,700.0,INK).wrap())
        .child(copy("Save a promise from a message. Check the notch to see whose turn it is.",16.0,460.0,SOFT).wrap())
        .child(col().padding(17.0).radius(16.0).gap(10.0).fill(c(SURFACE))
            .child(copy("Choose what stays",17.0,640.0,INK))
            .child(copy("Keep an encrypted inbox on this Mac with a key in Keychain, or start a temporary inbox that clears when you quit. You can change this later.",14.0,440.0,SOFT).wrap())
            .child(row().child(button("save-locally","Enable local saving",true,Pinkywing::enable_storage)))
            .child(row().child(button("temporary","Continue without saving",false,Pinkywing::finish_intro))))
        .child(row().child(button("sample","Explore a sample inbox",false,Pinkywing::examples)))
        .scroll(ScrollSpec::default()).shrink().min_h(0.0).grow(1.0));
    if s.unsaved {
        page.child(
            copy(
                "Could not save. Check Keychain access or start without saving.",
                13.0,
                540.0,
                INK,
            )
            .wrap(),
        )
    } else {
        page
    }
}

fn inbox_page(s: &Pinkywing) -> El {
    let offer = s.message.as_ref().and_then(|m| m.offer);
    let mut title = row().w_full().center_y().justify_between().child(
        text(if matches!(offer, Some(Offer::Completion(_))) {
            "Does this finish it?"
        } else if offer.is_some() {
            "Already tracking this?"
        } else if s.message.is_some() {
            "From a message"
        } else if s.draft.as_ref().is_some_and(|d| d.editing.is_some()) {
            "Edit commitment"
        } else if s.draft.as_ref().is_some_and(|d| d.review.is_some()) {
            "Review commitment"
        } else if s.draft.is_some() {
            "New commitment"
        } else {
            "Commitments"
        })
        .font(TextStyle::new(28.0, 680.0).tracking(-0.9))
        .color(c(INK)),
    );
    if s.draft.is_none() && s.message.is_none() {
        title = title.child(button(
            "briefing",
            if s.briefing { "Inbox" } else { "Today" },
            false,
            |s| s.briefing = !s.briefing,
        ));
        let count = s.inbox.due(reminders::now()).count();
        if count > 0 {
            title = title.child(
                row()
                    .key("due")
                    .role("button")
                    .focusable(true)
                    .label(format!("Review {count} due reminders"))
                    .center()
                    .h(29.0)
                    .px(12.0)
                    .radius(15.0)
                    .fill(c("#FFE4A9"))
                    .hover(c("#F5CD80"))
                    .on_press(Pinkywing::open_due)
                    .child(copy(format!("{count} due  ↗"), 12.5, 620.0, "#724311")),
            );
        }
    }
    let page = col()
        .w_full()
        .h_full()
        .fill(c(PAPER))
        .padding(23.0)
        .gap(12.0)
        .child(heading(s))
        .child(title);
    let page = if s.capture_blocked && (s.example || s.message.is_some() || s.draft.is_some()) {
        page.child(
            row()
                .w_full()
                .center_y()
                .gap(6.0)
                .child(
                    copy(
                        if s.example {
                            "Clear the sample before capturing a message."
                        } else {
                            "Finish this draft before capturing a message."
                        },
                        12.5,
                        520.0,
                        INK,
                    )
                    .wrap()
                    .shrink()
                    .grow(1.0),
                )
                .child(button("ack", "OK", false, |s| s.capture_blocked = false)),
        )
    } else {
        page
    };
    let page = if let Some(m) = &s.message {
        if let Some(offer) = offer
            && let Some(item) = s.inbox.get(offer.id())
        {
            page.child(offer_view(item, m, offer))
        } else {
            page.child(message_form(m))
        }
    } else if let Some(draft) = &s.draft {
        page.child(form(draft))
    } else if s.briefing {
        page.child(briefing(s))
    } else {
        let mut search = row()
            .w_full()
            .gap(6.0)
            .center_y()
            .h(35.0)
            .px(10.0)
            .radius(10.0)
            .fill(c(SURFACE))
            .border(1.0, c(LINE))
            .child(
                text_input(&s.query, TextStyle::new(13.5, 440.0))
                    .key("search")
                    .label("Search this list")
                    .single_line()
                    .grow(1.0)
                    .color(c(INK))
                    .placeholder("Search people, tasks or messages", c(SOFT))
                    .on_edit(|s: &mut Pinkywing| &mut s.query),
            );
        if !s.query.text.is_empty() {
            search = search.child(button("clear-search", "Clear", false, |s| {
                s.query = TextEdit::default()
            }));
        }
        let mut page = page.child(filters(s)).child(search).child(list(s));
        if s.deleted.is_some() {
            page = page.child(
                row()
                    .center_y()
                    .gap(6.0)
                    .child(copy("Commitment deleted", 13.0, 550.0, INK).grow(1.0))
                    .child(button("undo-delete", "Undo", true, Pinkywing::undo_delete))
                    .child(button("forget", "Dismiss", false, |s| s.deleted = None)),
            );
        }
        page
    };
    notice(s, page).child(footer(s))
}

fn notice(s: &Pinkywing, page: El) -> El {
    if let Some(message) = s.notice {
        page.child(
            row()
                .center_y()
                .gap(6.0)
                .child(copy(message, 13.0, 540.0, FOREST).wrap().shrink().grow(1.0))
                .child(button("dismiss-notice", "OK", false, |s| s.notice = None)),
        )
    } else {
        page
    }
}

fn footer(s: &Pinkywing) -> El {
    let status =
        |label: &str, color: &str| copy(label, 12.0, 465.0, color).wrap().shrink().grow(1.0);
    let bar = row().w_full().center_y().gap(6.0);
    if s.example {
        let bar = bar.child(status("Sample inbox  ·  Temporary", SOFT));
        return if s.message.is_none() && s.draft.is_none() {
            bar.child(button(
                "exit-sample",
                "Clear sample",
                false,
                Pinkywing::leave_sample,
            ))
        } else {
            bar
        };
    }
    if s.locked {
        return bar.child(status("Saved inbox unavailable. Changes are temporary. Check Keychain access or close other copies and restart.", "#924130"));
    }
    if s.store.is_some() {
        if s.confirm_disable {
            let hint = if s.remove_failed {
                "Couldn’t remove the saved file. Try again."
            } else {
                "Remove the saved file? Your inbox will stay open until you quit."
            };
            return col()
                .gap(5.0)
                .child(copy(hint, 12.0, 480.0, "#924130").wrap())
                .child(
                    bar.child(button("cancel-disable", "Cancel", false, |s| {
                        s.confirm_disable = false;
                        s.remove_failed = false;
                    }))
                    .child(button(
                        "remove",
                        "Remove saved file",
                        false,
                        Pinkywing::disable_storage,
                    )),
                );
        }
        return if s.unsaved {
            bar.child(status("Changes not saved. Keep the app open.", "#924130"))
                .child(button("retry", "Retry save", false, Pinkywing::changed))
        } else {
            bar.child(status("Inbox encrypted on this Mac", FOREST))
                .child(button("disable", "Stop saving", false, |s| {
                    s.confirm_disable = true
                }))
        };
    }
    let label = if s.unsaved {
        "Couldn’t enable saving. Changes are temporary."
    } else {
        "Changes last until you quit"
    };
    bar.child(status(label, if s.unsaved { "#924130" } else { SOFT }))
        .child(button(
            "store",
            "Enable local saving",
            false,
            Pinkywing::enable_storage,
        ))
}

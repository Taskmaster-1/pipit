use crate::Pinkywing;
use crate::inbox::{Filter, Inbox};
use crate::ui::{BIRD, c, copy};
use rune::{
    Align, App, AppHandle, AppSpec, Cx, El, KeyPolicy, OverlayInput, OverlayLevel, OverlayOptions,
    OverlaySpec, ScreenEdge, Spring, Transition, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec,
    col, row,
};
use std::time::Duration;

const SIZE: (f32, f32) = (438.0, 154.0);
const MINT: &str = "#C3F3A5";
const INK: &str = "#050706";

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Counts {
    mine: usize,
    waiting: usize,
    pub(crate) due: usize,
}

impl Counts {
    pub fn at(inbox: &Inbox, now: i64) -> Self {
        Self {
            mine: inbox.list(Filter::Mine).count(),
            waiting: inbox.list(Filter::Waiting).count(),
            due: inbox.due(now).count(),
        }
    }
}

#[derive(Default, Clone, Copy)]
struct Cutout {
    width: f32,
    height: f32,
}

impl Cutout {
    #[cfg(target_os = "macos")]
    fn primary() -> Self {
        use objc2::MainThreadMarker;
        use objc2_app_kit::NSScreen;
        let Some(screen) =
            MainThreadMarker::new().and_then(|mtm| NSScreen::screens(mtm).firstObject())
        else {
            return Self::default();
        };
        let height = screen.safeAreaInsets().top as f32;
        if height <= 0.0 {
            return Self::default();
        }
        let left = screen.auxiliaryTopLeftArea();
        let right = screen.auxiliaryTopRightArea();
        let width = (right.origin.x - left.origin.x - left.size.width) as f32;
        Self {
            width: width.clamp(0.0, 290.0),
            height: height.min(60.0),
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn primary() -> Self {
        Self::default()
    }

    fn margin(self) -> f32 {
        if self.height > 0.0 { 0.0 } else { 34.0 }
    }
}

#[derive(Default)]
pub struct Notch {
    target: Option<(usize, i64)>,
    confirming: bool,
    pub counts: Counts,
    pub bird: crate::bird::Bird,
    cutout: Cutout,
    expanded: bool,
    app: Option<AppHandle<Pinkywing>>,
}

impl Pinkywing {
    pub fn oldest_due(&self, now: i64) -> Option<(usize, i64)> {
        self.inbox
            .due(now)
            .filter_map(|i| Some((i.id, i.reminder?)))
            .min_by_key(|(id, at)| (*at, *id))
    }
    fn act_on_due(&mut self, target: (usize, i64), complete: bool) {
        if self.oldest_due(crate::reminders::now()) != Some(target)
            || self.draft.is_some()
            || self.message.is_some()
        {
            self.notice = Some("Review your current inbox before changing this reminder.");
            if let Some(handle) = &self.handle {
                handle.open();
            }
            return;
        }
        if complete {
            self.inbox.set_done(target.0, true);
            self.react(crate::bird::Gesture::Celebrate);
            self.changed();
        } else {
            self.remind(target.0, Some(crate::reminders::When::Hour));
        }
    }
}

impl Notch {
    pub fn dismiss(&mut self) {
        self.expanded = false;
        self.confirming = false;
    }
    pub fn set_target(&mut self, target: Option<(usize, i64)>) {
        if self.target != target {
            self.confirming = false;
        }
        self.target = target;
    }
    fn act(&mut self, done: bool) {
        let Some(target) = self.target else {
            return;
        };
        if done && !self.confirming {
            self.confirming = true;
            return;
        }
        self.confirming = false;
        if let Some(app) = &self.app {
            app.update(move |s, _| s.act_on_due(target, done));
        }
    }
    fn open(&self, filter: Option<Filter>) {
        if let Some(app) = &self.app {
            app.update(move |s, _| {
                if s.draft.is_none() && s.message.is_none() {
                    s.settings_open = false;
                    s.query = Default::default();
                    if let Some(f) = filter {
                        s.select(f);
                    } else {
                        s.open_due();
                    }
                }
            });
            app.open();
        }
    }
}
fn chip(
    key: &'static str,
    title: String,
    bg: &str,
    fg: &str,
    press: impl Fn(&mut Notch) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(title.clone())
        .h(30.0)
        .px(11.0)
        .radius(15.0)
        .center()
        .fill(c(bg))
        .hover(c(bg).alpha(0.83))
        .press_scale(0.95)
        .on_press(press)
        .child(copy(title, 12.8, 610.0, fg))
}

fn badge(n: usize) -> String {
    if n > 99 { "99+".into() } else { n.to_string() }
}

fn view(s: &Notch, cx: &mut Cx<Notch>) -> El {
    cx.reduced_motion(s.bird.still);
    let width = s.cutout.width + 94.0;
    let height = s.cutout.height.max(32.0);
    let radius = if s.expanded { 21.0 } else { 15.0 };
    let top = if s.cutout.height > 0.0 { 0.0 } else { radius };
    let corners = [top, top, radius, radius];
    let total = s.counts.mine + s.counts.waiting;
    let alert = s.counts.due > 0;
    let accent = if alert { "#FFD37F" } else { MINT };
    let action = if alert {
        format!("{} due  ↗", badge(s.counts.due))
    } else {
        "Open inbox  ↗".to_string()
    };
    let header = row()
        .key("wings")
        .w_full()
        .h(height)
        .center_y()
        .justify_between()
        .px(13.0)
        .child(s.bird.view(s.expanded, alert))
        .child(copy(
            badge(total),
            14.0,
            650.0,
            if alert { accent } else { "#FFFFFF" },
        ));
    let mut panel = col()
        .key("notch")
        .role("button")
        .label(format!(
            "Open Pinkywing. I owe {}. Waiting for {}. {} reminders due.",
            s.counts.mine, s.counts.waiting, s.counts.due
        ))
        .size(
            if s.expanded { width.max(364.0) } else { width },
            if s.expanded {
                height + if alert { 90.0 } else { 53.0 }
            } else {
                height
            },
        )
        .corners(corners)
        .clip_corners(corners)
        .fill(c(INK))
        .hit()
        .motion(Spring::new(0.31, 0.1))
        .on_pointer_move_local(|s: &mut Notch, p, _| {
            s.bird.look((p.x - 30.0) / 64.0, (p.y - 14.0) / 24.0)
        })
        .on_hover_change(|s: &mut Notch, inside, _| {
            s.expanded = inside;
            s.confirming = false;
            s.bird.react(crate::bird::Gesture::Rest);
        })
        .hover_delays(Duration::from_millis(100), Duration::from_millis(170))
        .on_press(|s: &mut Notch| s.open(None))
        .child(header);
    if s.expanded {
        panel = panel.child(
            row()
                .key("summary")
                .transition(Transition::opacity())
                .w_full()
                .h(44.0)
                .px(12.0)
                .center_y()
                .justify_between()
                .child(chip(
                    "mine",
                    format!("I owe   {}", badge(s.counts.mine)),
                    "#202523",
                    "#FFFFFF",
                    |s| s.open(Some(Filter::Mine)),
                ))
                .child(chip(
                    "waiting",
                    format!("Waiting   {}", badge(s.counts.waiting)),
                    "#202523",
                    "#FFFFFF",
                    |s| s.open(Some(Filter::Waiting)),
                ))
                .child(chip("review", action, accent, INK, |s| s.open(None))),
        );
        if alert {
            panel = panel.child(
                row()
                    .key("due-actions")
                    .w_full()
                    .h(36.0)
                    .px(14.0)
                    .center_y()
                    .justify_between()
                    .child(copy("Oldest due", 12.0, 520.0, "#FFD37F"))
                    .child(chip(
                        "snooze",
                        "Snooze 1h".into(),
                        "#262626",
                        "#FFFFFF",
                        |s| s.act(false),
                    ))
                    .child(chip(
                        "complete",
                        if s.confirming {
                            "Confirm done"
                        } else {
                            "Mark done"
                        }
                        .into(),
                        MINT,
                        INK,
                        |s| s.act(true),
                    )),
            );
        }
    }
    col().w_full().h_full().child(panel.self_center())
}

fn tray_icon() -> TrayIcon {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" width="40" height="40">{}</svg>"#,
        BIRD.body
    );
    let tree = resvg::usvg::Tree::from_str(&svg, &Default::default()).expect("valid bird SVG");
    let mut pixels = resvg::tiny_skia::Pixmap::new(40, 40).unwrap();
    resvg::render(&tree, Default::default(), &mut pixels.as_mut());
    TrayIcon::rgba(40, 40, pixels.take()).template(true)
}

pub fn run(mut app: App<Pinkywing>) {
    let cutout = Cutout::primary();
    let overlay = app.overlay(
        OverlaySpec {
            name: "Pinkywing notch",
            size: SIZE,
            edge: ScreenEdge::Top,
            align: Align::Center,
            margin: cutout.margin(),
            inset: 0.0,
            interactive: true,
            view,
        }
        .options(OverlayOptions {
            input: OverlayInput::Regions,
            keys: KeyPolicy::None,
            level: OverlayLevel::AboveStatus,
            ..Default::default()
        }),
        Notch {
            app: Some(app.handle()),
            cutout,
            ..Default::default()
        },
    );
    let handle = overlay.clone();
    let main = app.handle();
    app.handle().update(move |s, _| {
        s.timer = Some(crate::reminders::timer(main.clone()));
        s.handle = Some(main);
        if s.preferences.shortcut {
            s.register_capture();
        }
        if !s.preferences.focus {
            handle.show();
        }
        s.overlay = Some(handle);
        s.sync_notch();
    });
    let handle = overlay.clone();
    app = app.on_displays(move |_, _| {
        let cutout = Cutout::primary();
        handle.place(ScreenEdge::Top, cutout.margin());
        handle.update(move |s, _| s.cutout = cutout);
    });
    let menu = TraySpec::new("dev.pinkywing.desktop", "Pinkywing", tray_icon())
        .tooltip("Pinkywing")
        .menu(vec![
            TrayItem::action("open", "Open inbox"),
            TrayItem::action("selection", "Use selected message…"),
            TrayItem::action("shortcut", "Toggle quick capture (⌥ Space)"),
            TrayItem::action("settings", "Settings…"),
            TrayItem::action("toggle", "Toggle focus mode"),
            TrayItem::Separator,
            TrayItem::action("quit", "Quit Pinkywing"),
        ]);
    let main = app.handle();
    let tray = Tray::new(menu, move |event| match event {
        TrayEvent::Activate { .. } => main.open(),
        TrayEvent::Menu(id) => match id.as_str() {
            "open" => main.open(),
            "selection" => main.update(|s, _| s.read_selection()),
            "shortcut" => {
                main.update(|s, _| s.toggle_shortcut());
                main.open();
            }
            "settings" => {
                main.update(|s, _| s.show_settings());
                main.open();
            }
            "toggle" => main.update(|s, _| s.toggle_focus()),
            "quit" => main.quit(),
            _ => {}
        },
        _ => {}
    });
    if tray.is_ok() {
        app = app.keep_running();
    } else {
        eprintln!("Pinkywing menu unavailable. Running with the inbox only.");
    }
    if std::env::args().any(|arg| arg == "--smoke-notch") {
        assert!(tray.is_ok(), "Could not create the Pinkywing menu");
        let quit = app.handle();
        let probe = overlay.clone();
        app = app.windowless().args(Vec::new()).init(|| {
            let mut state = Pinkywing::default();
            state.examples();
            state
                .inbox
                .set_reminder(4, Some(crate::reminders::now() + 2));
            state
        });
        let (result, observed) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(3));
            let (send, receive) = std::sync::mpsc::channel();
            probe.update(move |s, _| {
                let _ = send.send(s.counts.due);
            });
            let due = receive.recv_timeout(Duration::from_secs(2)).ok();
            let _ = result.send(due);
            eprintln!("Synthetic reminders due on notch: {due:?}");
            eprintln!(
                "Native overlay {:?}, cutout {} x {} points",
                probe.availability(),
                cutout.width,
                cutout.height
            );
            quit.quit();
        });
        app.run();
        assert_eq!(observed.recv().unwrap(), Some(1));
        return;
    }
    app.run();
    drop(tray);
}

pub fn preview() {
    App::new(AppSpec::<Notch> {
        scenes: &[
            ("notch", |_| {}),
            ("peek", |s| s.expanded = true),
            ("alert", |s| {
                s.expanded = true;
                s.counts.due = 1;
                s.target = Some((4, 1));
            }),
        ],
        ..AppSpec::new(
            "Notch preview",
            SIZE,
            || Notch {
                cutout: Cutout {
                    width: 179.0,
                    height: 32.0,
                },
                counts: Counts::at(&Inbox::examples(), 0),
                ..Default::default()
            },
            view,
        )
    })
    .window_options(rune::WindowOptions {
        transparent: true,
        ..Default::default()
    })
    .run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_tap_only_arms_the_due_action() {
        let mut rt = rune::Runtime::new(
            Notch {
                expanded: true,
                counts: Counts {
                    due: 1,
                    ..Default::default()
                },
                target: Some((4, 5)),
                ..Default::default()
            },
            view,
            SIZE,
            rune::Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        let (x, y) = rt.find("complete").unwrap();
        rt.pointer_move(x, y);
        for _ in 0..25 {
            rt.frame(1.0 / 60.0);
        }
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.02);
        assert!(rt.state.confirming);
        rt.pointer_move(1.0, 150.0);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        assert!(!rt.state.confirming);
    }

    #[test]
    fn stale_target_or_draft_blocks_completion() {
        let mut s = Pinkywing::default();
        s.examples();
        s.inbox.set_reminder(1, Some(55));
        s.act_on_due((1, 54), true);
        assert!(!s.inbox.get(1).unwrap().done);
        s.compose();
        s.act_on_due((1, 55), true);
        assert!(!s.inbox.get(1).unwrap().done);
        s.draft = None;
        s.act_on_due((1, 55), false);
        assert!(s.inbox.get(1).unwrap().reminder.unwrap() > crate::reminders::now());
        s.inbox.set_reminder(1, Some(45));
        s.act_on_due((1, 45), true);
        assert!(s.inbox.get(1).unwrap().done);
        let mut panel = Notch::default();
        panel.set_target(Some((1, 55)));
        panel.act(true);
        assert!(panel.confirming);
        panel.set_target(Some((2, 55)));
        assert!(!panel.confirming);
    }
    #[test]
    fn count_only_open_items() {
        let mut inbox = Inbox::examples();
        assert_eq!(
            Counts::at(&inbox, 0),
            Counts {
                mine: 3,
                waiting: 1,
                due: 0,
            }
        );
        inbox.set_done(1, true);
        assert_eq!(Counts::at(&inbox, 0).waiting, 0);
        inbox.set_done(0, false);
        assert_eq!(Counts::at(&inbox, 0).mine, 4);
        assert_eq!(badge(200), "99+");
        let _ = tray_icon();
    }

    #[test]
    fn hover_ignores_flybys_and_retracts_after_exit() {
        let mut rt = rune::Runtime::new(
            Notch::default(),
            view,
            SIZE,
            rune::Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        rt.frame(0.0);
        let (x, y) = rt.find("notch").unwrap();
        let compact = rt.presented("notch").unwrap().0;
        rt.pointer_move(x, y);
        rt.frame(0.04);
        rt.pointer_move(1.0, 100.0);
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
        }
        assert!(!rt.state.expanded);
        rt.pointer_move(x, y);
        for _ in 0..48 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.state.expanded);
        assert!(rt.find("summary").is_some());
        assert!(rt.presented("notch").unwrap().0[2] > compact[2]);
        rt.pointer_move(1.0, 100.0);
        for _ in 0..48 {
            rt.frame(1.0 / 60.0);
        }
        assert!(!rt.state.expanded);
        assert_eq!(rt.presented("notch").unwrap().0, compact);
    }
}

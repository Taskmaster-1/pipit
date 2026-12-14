//! The overlay only receives gestures, counts and appearance, never a message.
use crate::Pinkywing;
use crate::ui::c;
use rune::{Beat, El, Icon, Sequence, Spring, el, icon};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Feather {
    #[default]
    Rose,
    Mint,
    Gold,
}
impl Feather {
    pub fn color(self) -> &'static str {
        match self {
            Self::Rose => "#FFB7C7",
            Self::Mint => "#C6F5BE",
            Self::Gold => "#FFD37F",
        }
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    #[default]
    Rest,
    Capture,
    Celebrate,
    Due,
}

#[derive(Default)]
pub struct Bird {
    gesture: Gesture,
    generation: u64,
    gaze: [f32; 2],
    pub feather: Feather,
    pub still: bool,
}

const BODY: Icon = Icon {
    name: "companion",
    view: 32.0,
    body: r#"<path fill="currentColor" d="M1 10 13 14C13 3 25 1 27 10L32 13 27 15Q23 29 6 25L11 21Q5 18 1 10Z"/><path fill="white" opacity=".65" d="M2 10Q10 26 20 17Q15 17 2 10Z"/>"#,
};
const IDLE: &[Beat] = &[
    Beat::new(0.0),
    Beat::new(1.55).scale(1.065).translate(0.0, -0.7),
    Beat::new(3.15),
    Beat::new(4.3).rotate(-0.13),
    Beat::new(5.1),
    Beat::new(6.7).scale(1.052),
    Beat::new(8.2),
    Beat::new(9.8).scale(1.055),
    Beat::new(11.4),
    Beat::new(13.4).scale(1.05),
    Beat::new(15.0),
    Beat::new(16.0).rotate(0.13).translate(0.0, 1.4),
];
const BLINK: &[Beat] = &[
    Beat::new(0.0),
    Beat::new(2.25),
    Beat::new(2.35).scale(0.0),
    Beat::new(2.45),
    Beat::new(6.25),
    Beat::new(6.35).scale(0.0),
    Beat::new(6.45),
    Beat::new(10.55),
    Beat::new(10.65).scale(0.0),
    Beat::new(10.75),
    Beat::new(15.2),
    Beat::new(15.5).scale(0.0),
];
const FLIGHT: &[Beat] = &[
    Beat::new(0.0),
    Beat::new(0.12).scale(0.84).translate(-3.0, 2.0),
    Beat::new(0.34).translate(7.0, -4.0).rotate(-0.32),
    Beat::new(0.56).translate(9.0, 2.0).rotate(0.12),
    Beat::new(0.76).translate(4.0, -3.0),
    Beat::new(1.0),
];
const CHEER: &[Beat] = &[
    Beat::new(0.0),
    Beat::new(0.16)
        .scale(1.2)
        .translate(0.0, -3.0)
        .rotate(-0.36),
    Beat::new(0.31).rotate(0.24),
    Beat::new(0.48).translate(0.0, -3.0).rotate(-0.21),
    Beat::new(0.8),
];
const NUDGE: &[Beat] = &[
    Beat::new(0.0),
    Beat::new(0.35).translate(5.0, 2.0).rotate(0.23),
    Beat::new(0.53).rotate(-0.22),
    Beat::new(0.77).translate(5.0, 2.0).rotate(0.23),
    Beat::new(1.2),
];

impl Bird {
    pub fn react(&mut self, gesture: Gesture) {
        self.gesture = gesture;
        self.generation = self.generation.wrapping_add(1);
    }
    pub fn look(&mut self, x: f32, y: f32) {
        self.gaze = [x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0)];
    }
    pub fn view(&self, hover: bool, due: bool) -> El {
        let mut pupil = el()
            .key("pupil")
            .absolute(16.7, 7.6)
            .size(3.2, 3.2)
            .radius(1.6)
            .fill(c("#102824"));
        let mut pose = el()
            .size(27.0, 27.0)
            .child(icon(&BODY, 27.0).color(c(if due { "#FFD37F" } else { self.feather.color() })))
            .child(
                el().absolute(16.3, 9.1)
                    .size(3.9, 1.15)
                    .radius(0.55)
                    .fill(c("#102824")),
            );
        if self.still {
            return pose.child(pupil);
        }
        if hover {
            pupil = pupil
                .offset(self.gaze[0] * 1.1, self.gaze[1] * 1.1)
                .motion(Spring::new(0.14, 0.0));
        } else if !due {
            pupil = pupil.sequence(Sequence::new(BLINK));
        }
        pose = pose
            .child(pupil)
            .rotate(if hover { -0.16 } else { 0.0 })
            .offset(if hover { 3.0 } else { 0.0 }, 0.0)
            .motion(Spring::new(0.33, 0.15));
        if !hover && !due {
            pose = pose.sequence(Sequence::new(IDLE));
        }
        let mut stage = el()
            .size(27.0, 27.0)
            .key(format!("bird-{}", self.generation))
            .child(pose);
        if let Some(track) = match self.gesture {
            Gesture::Rest => None,
            Gesture::Celebrate => Some(CHEER),
            Gesture::Capture => Some(FLIGHT),
            Gesture::Due => Some(NUDGE),
        } {
            stage = stage.sequence(Sequence::new(track));
        }
        stage
    }
}
impl Pinkywing {
    pub fn react(&self, gesture: Gesture) {
        if self.preferences.sounds
            && !self.preferences.focus
            && !self.example
            && self.handle.is_some()
        {
            let tone = match gesture {
                Gesture::Celebrate => "Glass",
                Gesture::Capture => "Pop",
                _ => return,
            };
            std::thread::spawn(move || {
                let _ = std::process::Command::new("/usr/bin/afplay")
                    .arg(format!("/System/Library/Sounds/{tone}.aiff"))
                    .status();
            });
        }
        if let Some(panel) = &self.overlay {
            panel.update(move |s, _| s.bird.react(gesture));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_gaze_and_repeated_events() {
        let mut bird = Bird::default();
        bird.look(10.0, -8.0);
        assert_eq!(bird.gaze, [1.0, -1.0]);
        for gesture in [
            Gesture::Capture,
            Gesture::Celebrate,
            Gesture::Due,
            Gesture::Due,
        ] {
            bird.react(gesture);
            let _ = bird.view(false, gesture == Gesture::Due);
        }
        assert_eq!(bird.generation, 4);
    }
}

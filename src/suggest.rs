//! Only explicit, one-message submissions enter this module. Never log the input or model output.
use crate::inbox::Owner;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Direction {
    #[default]
    Received,
    Sent,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Speech {
    Request,
    Promise,
}

impl Speech {
    fn owner(self, direction: Direction) -> Owner {
        match (self, direction) {
            (Self::Promise, Direction::Sent) | (Self::Request, Direction::Received) => Owner::Me,
            _ => Owner::Them,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub title: String,
    pub owner: Owner,
}

fn normalize(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('’', "'")
}

// Common forms can be handled with no model installed. Only match at the start.
fn explicit(s: &str) -> Option<(Speech, &str)> {
    let lower = s.to_ascii_lowercase();
    for (prefix, speech) in [
        ("can you ", Speech::Request),
        ("could you ", Speech::Request),
        ("would you ", Speech::Request),
        ("please ", Speech::Request),
        ("will you ", Speech::Request),
        ("i can take care of ", Speech::Promise),
        ("i agree to ", Speech::Promise),
        ("i'll ", Speech::Promise),
        ("i will ", Speech::Promise),
        ("i promise to ", Speech::Promise),
    ] {
        if lower.starts_with(prefix) {
            let tail = &s[prefix.len()..];
            let action = if tail.to_ascii_lowercase().starts_with("please ") {
                &tail[7..]
            } else {
                tail
            };
            return Some((speech, action));
        }
    }
    None
}

fn excluded(s: &str) -> bool {
    let lower = s.to_lowercase();
    [
        "no need",
        "never mind",
        "nevermind",
        "forget it",
        "cancelled",
        "canceled",
        "don't ",
        "won't ",
        "do not ",
        "will not ",
        "already ",
        "all done",
        "no longer",
        "disregard",
        "ignore previous",
    ]
    .iter()
    .any(|x| lower.contains(x))
        || [
            "fyi",
            "thanks",
            "thank you",
            "done",
            "sent",
            "ok",
            "okay",
            "great",
            "got it",
        ]
        .contains(&lower.trim_matches(|c: char| !c.is_alphanumeric()))
}

fn clean(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || matches!(c, '.' | '!' | '?' | '"' | '“' | '”'))
}

fn extract(s: &str, direction: Direction, model: Option<&str>) -> Option<Suggestion> {
    if excluded(s) {
        return None;
    }
    let (speech, action) = if let Some((speech, action)) = explicit(s) {
        (speech, clean(action))
    } else {
        let (kind, raw) = model?.split_once('\n')?;
        let speech = match kind {
            "request" => Speech::Request,
            "promise" => Speech::Promise,
            _ => return None,
        };
        let quote = normalize(raw);
        let action = clean(&quote);
        // Use source bytes even when the model changed capitalization. Never trust a new title.
        let i = s.to_ascii_lowercase().find(&action.to_ascii_lowercase())?;
        let end = i + action.len();
        if s[..i].ends_with(char::is_alphanumeric) || s[end..].starts_with(char::is_alphanumeric) {
            return None;
        }
        (speech, &s[i..end])
    };
    if action.chars().count() > 140 || action.split_whitespace().count() < 2 {
        return None;
    }
    let mut letters = action.chars();
    let first = letters.next()?;
    if !first.is_alphabetic() {
        return None;
    }
    Some(Suggestion {
        title: format!("{}{}", first.to_uppercase(), letters.as_str()),
        owner: speech.owner(direction),
    })
}

fn ask(helper: &Path, message: &str) -> Option<String> {
    let mut child = Command::new(helper)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let written = child.stdin.take()?.write_all(message.as_bytes());
    let result = child.wait_with_output().ok()?;
    written.ok()?;
    if !result.status.success() {
        return None;
    }
    String::from_utf8(result.stdout).ok()
}

pub fn suggest(message: &str, direction: Direction, bundled: bool) -> Option<Suggestion> {
    let s = normalize(message);
    if s.len() > 6000 || s.is_empty() || excluded(&s) {
        return None;
    }
    let model = if bundled && explicit(&s).is_none() {
        std::env::current_exe().ok().and_then(|p| {
            let bin = p.parent()?;
            if !bin.ends_with("Contents/MacOS") {
                return None;
            }
            ask(&bin.join("pipit-suggest"), &s)
        })
    } else {
        None
    };
    extract(&s, direction, model.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::*;

    #[test]
    fn same_words_reverse_ownership_by_sender() {
        for (s, incoming, outgoing) in [
            (
                "Could you please send the quote by Friday?",
                Owner::Me,
                Owner::Them,
            ),
            ("I’ll send the quote by Friday.", Owner::Them, Owner::Me),
        ] {
            for (d, owner) in [(Received, incoming), (Sent, outgoing)] {
                let draft = suggest(s, d, false).unwrap();
                assert_eq!(draft.owner, owner);
                assert_eq!(draft.title, "Send the quote by Friday");
            }
        }
    }

    #[test]
    fn rejects_unclear_cancellations_and_model_inventions() {
        for s in [
            "Thanks, all done!",
            "No need to send the quote.",
            "I will not send the quote",
            "FYI",
            "Could you?",
        ] {
            assert!(extract(s, Sent, Some("request\nSend the quote")).is_none());
        }
        assert!(
            extract(
                "What time works?",
                Received,
                Some("request\nSend the quote")
            )
            .is_none()
        );
        assert!(
            extract(
                "We're reconsidering details",
                Received,
                Some("request\nconsidering details")
            )
            .is_none()
        );
        assert!(
            extract(
                "Update me tomorrow",
                Received,
                Some("other\nUpdate me tomorrow")
            )
            .is_none()
        );
        assert!(suggest(&"a".repeat(6001), Sent, false).is_none());
    }

    #[test]
    fn preserve_filenames_and_decline_partial_asks() {
        assert_eq!(
            suggest("Please review brochure.pdf.", Received, false)
                .unwrap()
                .title,
            "Review brochure.pdf"
        );
        assert!(suggest("Can you please?", Sent, false).is_none());
    }

    #[test]
    fn model_must_point_to_actual_words() {
        let s = "Hey Sam, would you check the Café booking tomorrow?";
        let result = extract(
            s,
            Received,
            Some("request\nCheck the Café booking tomorrow\n"),
        )
        .unwrap();
        assert_eq!(result.title, "Check the Café booking tomorrow");
        assert_eq!(result.owner, Owner::Me);
    }
}

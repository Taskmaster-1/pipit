use crate::Pinkywing;
use crate::inbox::{Filter, Inbox, Item};
use chrono::{DateTime, Datelike, Days, Local, TimeZone, Weekday};
use rune::AppHandle;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

pub fn now() -> i64 {
    Local::now().timestamp()
}

pub fn label(at: i64) -> String {
    Local
        .timestamp_opt(at, 0)
        .single()
        .map(|time| time.format("%a, %b %-d · %-I:%M %p").to_string())
        .unwrap_or_else(|| "Invalid reminder".to_owned())
}

#[derive(Clone, Copy)]
pub enum When {
    Hour,
    Tomorrow,
    Weekday(Weekday),
    Exact(i64),
}

impl When {
    pub fn at(self, time: DateTime<Local>) -> Option<i64> {
        let days = match self {
            Self::Hour => return time.timestamp().checked_add(3600),
            Self::Tomorrow => 1,
            Self::Exact(at) => return (at > time.timestamp()).then_some(at),
            Self::Weekday(day) => {
                let target = day.num_days_from_monday();
                let today = time.weekday().num_days_from_monday();
                (target + 7 - today) % 7
            }
        };
        let date = time.date_naive().checked_add_days(Days::new(days.into()))?;
        let at = date
            .and_hms_opt(9, 0, 0)?
            .and_local_timezone(Local)
            .earliest()?;
        (at > time).then_some(at.timestamp())
    }

    pub fn custom(value: &str, now: DateTime<Local>) -> Option<Self> {
        let time = chrono::NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %H:%M")
            .ok()?
            .and_local_timezone(Local)
            .single()?;
        (time > now).then_some(Self::Exact(time.timestamp()))
    }

    // Show a dated suggestion for one unambiguous local day. Never auto-schedule.
    pub fn weekday_hint(item: &Item, time: DateTime<Local>) -> Option<Self> {
        let text = if item.source.is_empty() {
            &item.title
        } else {
            &item.source
        };
        let lower = text.to_lowercase();
        let words: Vec<_> = lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let mut days = words
            .iter()
            .enumerate()
            .filter(|(_, w)| matches!(**w, "today" | "tomorrow") || w.parse::<Weekday>().is_ok());
        let (idx, day) = days.next()?;
        if days.next().is_some() {
            return None;
        }
        let before = idx.checked_sub(1).map(|i| words[i]);
        let after = words.get(idx + 1).copied();
        let hour = match after {
            Some("afternoon") => 14,
            Some("evening") => 18,
            Some("noon") => 12,
            Some("at") => return None,
            Some(w) if w.starts_with(|c: char| c.is_ascii_digit()) => return None,
            _ => 9,
        };
        let days = match *day {
            "tomorrow" => 1,
            "today" => 0,
            _ => {
                let weekday = day.parse::<Weekday>().ok()?;
                if !matches!(before, Some("by" | "on" | "next" | "this"))
                    && !matches!(after, Some("afternoon" | "morning" | "evening" | "noon"))
                {
                    return None;
                }
                if hour == 9 && before != Some("next") {
                    let at = Self::Weekday(weekday).at(time)?;
                    return (Some(at) != Self::Tomorrow.at(time)).then_some(Self::Exact(at));
                }
                let offset = (weekday.num_days_from_monday() + 7
                    - time.weekday().num_days_from_monday())
                    % 7;
                if offset == 0 && before == Some("next") {
                    7
                } else {
                    offset
                }
            }
        };
        let date = time.date_naive().checked_add_days(Days::new(days.into()))?;
        let stamp = date
            .and_hms_opt(hour, 0, 0)?
            .and_local_timezone(Local)
            .single()?
            .timestamp();
        (stamp > time.timestamp() && Some(stamp) != Self::Tomorrow.at(time))
            .then_some(Self::Exact(stamp))
    }
}

impl Inbox {
    pub fn due(&self, now: i64) -> impl Iterator<Item = &Item> {
        [Filter::Mine, Filter::Waiting]
            .into_iter()
            .flat_map(|f| self.list(f))
            .filter(move |item| item.reminder.is_some_and(|at| at <= now))
    }

    pub fn next_alarm(&self, now: i64) -> Option<i64> {
        [Filter::Mine, Filter::Waiting]
            .into_iter()
            .flat_map(|f| self.list(f))
            .filter_map(|item| item.reminder)
            .filter(|at| *at > now)
            .min()
    }
}

impl Pinkywing {
    pub fn custom_reminder(&mut self, id: usize) {
        match When::custom(&self.custom_time.text, Local::now()) {
            Some(w) => {
                self.notice = None;
                self.remind(id, Some(w));
            }
            None => {
                self.notice = Some(
                    "Use a future local date and time, for example 2030-04-12 14:30. Avoid ambiguous hours.",
                )
            }
        }
    }

    pub fn remind(&mut self, id: usize, when: Option<When>) {
        let at = match when {
            None => None,
            Some(w) => {
                let Some(time) = w.at(Local::now()) else {
                    return;
                };
                Some(time)
            }
        };
        self.custom_time = Default::default();
        self.inbox.set_reminder(id, at);
        self.reminder_for = None;
        self.changed();
    }

    pub fn open_due(&mut self) {
        if self.message.is_some() || self.draft.is_some() {
            return;
        }
        let next = self
            .inbox
            .due(now())
            .min_by_key(|item| (item.reminder, item.id))
            .map(|item| (item.filter(), item.id));
        if let Some((filter, id)) = next {
            self.query = Default::default();
            self.select(filter);
            self.expanded = Some(id);
            self.reminder_for = Some(id);
        }
    }

    pub fn preview_due(&mut self) {
        self.examples();
        self.inbox.set_reminder(4, Some(now() - 300));
        self.open_due();
    }
}

// Sleep indefinitely with no pending reminders. With a future deadline, recheck
// the wall clock at least once a minute so sleep and time changes don't leave a
// stale relative timeout. Only wake Rune when a deadline actually arrives.
pub fn timer(handle: AppHandle<Pinkywing>) -> Sender<Option<i64>> {
    let (send, receive) = mpsc::channel::<Option<i64>>();
    std::thread::spawn(move || {
        while let Ok(mut alarm) = receive.recv() {
            while let Some(at) = alarm {
                let seconds = at.saturating_sub(now());
                if seconds <= 0 {
                    handle.update(|s, _| s.sync_notch());
                    break;
                }
                match receive.recv_timeout(Duration::from_secs(seconds.min(60) as u64)) {
                    Ok(next) => alarm = next,
                    Err(RecvTimeoutError::Timeout) => continue,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        }
    });
    send
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_time_and_custom_reminder_need_an_unambiguous_future() {
        let now = Local
            .with_ymd_and_hms(2026, 12, 14, 11, 0, 0)
            .single()
            .unwrap();
        let next = Local
            .with_ymd_and_hms(2026, 12, 21, 14, 0, 0)
            .single()
            .unwrap()
            .timestamp();
        let mut inbox = Inbox::default();
        for (text, expected) in [
            ("Please call next Monday afternoon", Some(next)),
            ("by Tuesday or Wednesday", None),
            ("tomorrow at 4", None),
        ] {
            let id = inbox.add(text, "", "", crate::inbox::Owner::Me).unwrap();
            assert_eq!(
                When::weekday_hint(inbox.get(id).unwrap(), now).and_then(|w| w.at(now)),
                expected
            );
        }
        assert_eq!(
            When::custom("2026-12-21 14:00", now).unwrap().at(now),
            Some(next)
        );
        assert!(When::custom("2026-02-30 11:30", now).is_none());
        assert!(When::custom("2026-12-14 10:30", now).is_none());
    }

    #[test]
    fn calendar_reminders_use_local_mornings_and_never_roll_today_to_next_week() {
        let at = Local
            .with_ymd_and_hms(2026, 12, 31, 18, 10, 0)
            .single()
            .unwrap();
        let jan = Local
            .with_ymd_and_hms(2027, 1, 1, 9, 0, 0)
            .single()
            .unwrap();
        assert_eq!(When::Tomorrow.at(at), Some(jan.timestamp()));
        assert_eq!(When::Hour.at(at), Some(at.timestamp() + 3600));
        assert_eq!(When::Weekday(Weekday::Thu).at(at), None);
        let inbox = Inbox::examples();
        let item = inbox.get(4).unwrap();
        assert!(When::weekday_hint(item, at).is_none());
        let wed = at - Days::new(1);
        assert_eq!(
            When::weekday_hint(item, wed).unwrap().at(wed),
            Some(jan.timestamp())
        );
    }

    #[test]
    fn deadline_order_and_reopening_never_revive_a_finished_alarm() {
        let mut inbox = Inbox::examples();
        inbox.set_reminder(2, Some(120));
        inbox.set_reminder(1, Some(100));
        assert_eq!(inbox.next_alarm(90), Some(100));
        assert_eq!(inbox.due(100).next().unwrap().id, 1);
        assert_eq!(inbox.next_alarm(100), Some(120));
        inbox.resolve(1, "Confirmed the venue.");
        inbox.set_done(1, false);
        inbox.set_done(2, true);
        inbox.set_done(2, false);
        assert_eq!(inbox.due(500).count(), 0);
        assert!(inbox.next_alarm(0).is_none());
    }
}

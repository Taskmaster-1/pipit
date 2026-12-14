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
}

impl When {
    pub fn at(self, time: DateTime<Local>) -> Option<i64> {
        let days = match self {
            Self::Hour => return time.timestamp().checked_add(3600),
            Self::Tomorrow => 1,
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

    // Only offer a day if the message has one unambiguous "by <weekday>" phrase.
    // No relative phrase is scheduled without a button press.
    pub fn weekday_hint(item: &Item, time: DateTime<Local>) -> Option<Self> {
        let text = if item.source.is_empty() {
            &item.title
        } else {
            &item.source
        };
        let words = text
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty())
            .collect::<Vec<_>>();
        let mut days = words
            .iter()
            .enumerate()
            .filter_map(|(i, w)| w.parse::<Weekday>().ok().map(|day| (i, day)));
        let (i, day) = days.next()?;
        if i == 0 || !words[i - 1].eq_ignore_ascii_case("by") || days.next().is_some() {
            return None;
        }
        let hint = Self::Weekday(day);
        (hint.at(time)? != Self::Tomorrow.at(time)?).then_some(hint)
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

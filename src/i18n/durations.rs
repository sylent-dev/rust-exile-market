//! The times the interface writes: an age, rounded down, and a wait, rounded up.

use std::time::Duration;

use super::ids::{
    AGE_DAYS, AGE_HOURS, AGE_MINUTES, AGE_NOW, SHORT_AGE_DAYS, SHORT_AGE_HOURS, SHORT_AGE_MINUTES,
    SHORT_AGE_NOW, WAIT_MINUTES, WAIT_SECONDS,
};
use super::{Message, Translator};

/// An age in its largest unit, rounded down.
enum Age {
    /// Less than a minute.
    Now,
    Minutes(u64),
    Hours(u64),
    Days(u64),
}

impl Age {
    fn of(age: Duration) -> Self {
        let minutes = age.as_secs() / 60;
        match minutes {
            0 => Self::Now,
            1..60 => Self::Minutes(minutes),
            60..1440 => Self::Hours(minutes / 60),
            _ => Self::Days(minutes / 1440),
        }
    }
}

/// A wait in the unit that tells it, rounded up so that it never ends too soon: seconds under
/// a minute, minutes from it.
enum Wait {
    Seconds(u64),
    Minutes(u64),
}

impl Wait {
    fn of(wait: Duration) -> Self {
        let seconds = wait.as_secs() + u64::from(wait.subsec_nanos() > 0);
        if seconds < 60 {
            Self::Seconds(seconds)
        } else {
            Self::Minutes(seconds.div_ceil(60))
        }
    }
}

impl Translator {
    /// How long ago something happened, rounded down: `12m ago`, `3h ago`, `2d ago`.
    #[must_use]
    pub fn age(&self, age: Duration) -> String {
        match Age::of(age) {
            Age::Now => self.format(AGE_NOW, None),
            Age::Minutes(minutes) => self.format_with(AGE_MINUTES, "minutes", minutes),
            Age::Hours(hours) => self.format_with(AGE_HOURS, "hours", hours),
            Age::Days(days) => self.format_with(AGE_DAYS, "days", days),
        }
    }

    /// The same ([`Self::age`]) in the narrow column of a list: `<1m`, `12m`, `3h`, `2d`.
    #[must_use]
    pub fn short_age(&self, age: Duration) -> String {
        match Age::of(age) {
            Age::Now => self.format(SHORT_AGE_NOW, None),
            Age::Minutes(minutes) => self.format_with(SHORT_AGE_MINUTES, "minutes", minutes),
            Age::Hours(hours) => self.format_with(SHORT_AGE_HOURS, "hours", hours),
            Age::Days(days) => self.format_with(SHORT_AGE_DAYS, "days", days),
        }
    }

    /// A wait in a sentence: `8s` under a minute, `4m` from it.
    #[must_use]
    pub fn wait(&self, wait: Duration) -> String {
        match Wait::of(wait) {
            Wait::Seconds(seconds) => self.format_with(WAIT_SECONDS, "seconds", seconds),
            Wait::Minutes(minutes) => self.format_with(WAIT_MINUTES, "minutes", minutes),
        }
    }

    /// A wait as the countdown of the waiting block writes it: its number, the one of the
    /// sentence ([`Self::wait`]), and its unit, written under it.
    #[must_use]
    pub fn countdown(&self, wait: Duration) -> (u64, String) {
        match Wait::of(wait) {
            Wait::Seconds(seconds) => (seconds, self.text(Message::CountdownSeconds)),
            Wait::Minutes(minutes) => (minutes, self.text(Message::CountdownMinutes)),
        }
    }
}

#[cfg(test)]
mod tests;

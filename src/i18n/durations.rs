//! The times the interface writes: an age, rounded down, and a wait, rounded up.

use std::time::Duration;

use super::ids::{AGE_DAYS, AGE_HOURS, AGE_MINUTES, AGE_NOW, WAIT_MINUTES, WAIT_SECONDS};
use super::{Message, Translator};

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
        let minutes = age.as_secs() / 60;
        let (id, name, count) = match minutes {
            0 => return self.format(AGE_NOW, None),
            1..60 => (AGE_MINUTES, "minutes", minutes),
            60..1440 => (AGE_HOURS, "hours", minutes / 60),
            _ => (AGE_DAYS, "days", minutes / 1440),
        };
        self.format_with(id, name, count)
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

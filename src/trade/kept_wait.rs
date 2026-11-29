//! A wait before the next request to the trade site, whose end is kept in a file of the cache
//! directory: closing the application and launching it again doesn't end the wait, and the
//! file is read again before each request, so that two Exile Market that run at once, on the
//! same cache directory, share it too.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use serde::{Deserialize, Serialize};

use super::limits::LONGEST_REFUSAL_WAIT;
use crate::files;
use crate::logging;

/// Changed with the shape of [`KeptEnd`]: a file of another version is ignored.
const VERSION: u32 = 1;
/// The longest file read: the end of a wait weighs about a hundred bytes.
const MAX_BYTES: u64 = 64 * 1024;

/// A wait as this Exile Market knows it, and the file that keeps its end.
#[derive(Debug)]
#[cfg_attr(test, derive(Default))]
pub(super) struct KeptWait {
    /// Its end, on the clock that never goes back.
    until: Option<Instant>,
    /// The end its file told when last read or written: a file that still tells it holds
    /// nothing new, and its time, read again on the other clock, would differ by a moment.
    end_in_file: Option<SystemTime>,
    /// Where its end is kept; without a cache directory, the wait ends with the application.
    file: Option<WaitFile>,
    /// The log already says that the file can't be read, until it reads again.
    has_logged_unreadable: bool,
}

/// The file `name` of the cache directory `directory`, which keeps the end of a wait.
#[derive(Debug)]
struct WaitFile {
    directory: PathBuf,
    name: &'static str,
}

/// The end of a wait as its file keeps it: a time of the clock of the system, the only one
/// that goes on from one launch to the next, and that two Exile Market share.
#[derive(Debug, Serialize, Deserialize)]
struct KeptEnd {
    until: SystemTime,
}

impl KeptWait {
    /// The wait kept in the file `name` of `directory`, when it isn't over, and every wait
    /// to come kept there in turn. Without a directory, a wait ends with the application.
    pub fn kept_in(directory: Option<PathBuf>, name: &'static str) -> Self {
        let mut wait = Self {
            until: None,
            end_in_file: None,
            file: directory.map(|directory| WaitFile { directory, name }),
            has_logged_unreadable: false,
        };
        // Read at the launch, so that the log tells a wait under way from its first lines.
        wait.read_again();
        wait
    }

    /// The end of the wait this Exile Market knows, while it is after `now`: what a request
    /// would wait for, told without reading the file.
    pub fn until(&self, now: Instant) -> Option<Instant> {
        self.until.filter(|&until| until > now)
    }

    /// The end of the wait, while it is after `now`, its file read again first: asked before
    /// each request, since another Exile Market may have written a wait meanwhile.
    pub fn until_read_again(&mut self, now: Instant) -> Option<Instant> {
        self.read_again();
        self.until(now)
    }

    /// Waits until `until` at least, and keeps that end in the file: a wait already longer
    /// stays, in memory and in the file, whichever Exile Market wrote it.
    pub fn extend(&mut self, until: Instant) {
        self.read_again();
        if self.until.is_some_and(|known| known >= until) {
            return;
        }
        self.until = Some(until);
        if let Some(written) = self.file.as_ref().and_then(|file| file.keep(until)) {
            self.end_in_file = Some(written);
        }
    }

    /// Takes in the wait of the file when it changed and is the longest of the two: a file
    /// that tells a shorter wait, or none, ends nothing.
    fn read_again(&mut self) {
        let Some(file) = &self.file else { return };
        let kept = match file.read() {
            Ok(kept) => {
                self.has_logged_unreadable = false;
                kept
            }
            Err(error) => {
                // Once: every request would say the same, until a wait is written again.
                if !self.has_logged_unreadable {
                    log::warn!(
                        "{} can't be read, the wait it may keep is ignored: {error}",
                        logging::without_home(&file.path()).display()
                    );
                    self.has_logged_unreadable = true;
                }
                return;
            }
        };
        let Some(kept) = kept else { return };
        if self.end_in_file == Some(kept) {
            return;
        }
        self.end_in_file = Some(kept);
        let left = match wait_left(kept, SystemTime::now()) {
            WaitLeft::For(left) => left,
            WaitLeft::Over => return,
            WaitLeft::TooLong(left) => {
                log::warn!(
                    "Trade site: the wait kept in {} would last {} s, more than a refusal \
                     asks: ignored",
                    file.name,
                    left.as_secs()
                );
                return;
            }
        };
        let until = Instant::now() + left;
        if self.until.is_none_or(|known| until > known) {
            log::info!(
                "Trade site: the wait kept in {}, {} s left",
                file.name,
                left.as_secs()
            );
            self.until = Some(until);
        }
    }
}

impl WaitFile {
    /// Where the file is.
    fn path(&self) -> PathBuf {
        self.directory.join(self.name)
    }

    /// The end of the wait the file keeps, if there is a file of this version; an error when
    /// it can't be read.
    fn read(&self) -> io::Result<Option<SystemTime>> {
        let kept: Option<KeptEnd> = files::read_versioned_json(&self.path(), VERSION, MAX_BYTES)?;
        Ok(kept.map(|kept| kept.until))
    }

    /// Keeps the end `until` of the wait, and gives it as the file tells it; a failure is
    /// logged, and the wait then ends with the application.
    fn keep(&self, until: Instant) -> Option<SystemTime> {
        let left = until.saturating_duration_since(Instant::now());
        let written = SystemTime::now()
            .checked_add(left)
            .ok_or_else(|| io::Error::other("its end is beyond the clock of the system"))
            .and_then(|until| {
                files::write_versioned_json(&self.directory, self.name, VERSION, &KeptEnd { until })
                    .map(|()| until)
            });
        written
            .inspect_err(|error| {
                log::warn!(
                    "The wait of the trade site couldn't be kept in {}: {error}",
                    logging::without_home(&self.path()).display()
                );
            })
            .ok()
    }
}

/// What is left of a wait kept in a file.
#[derive(Debug, PartialEq, Eq)]
enum WaitLeft {
    /// Nothing: its end is past.
    Over,
    /// This long.
    For(Duration),
    /// This long, more than a refusal can ask: the time of a clock set back since, or of a
    /// file written by hand, which is ignored.
    TooLong(Duration),
}

/// What is left at `clock` of a wait kept until `until`.
fn wait_left(until: SystemTime, clock: SystemTime) -> WaitLeft {
    // An error when `until` is before `clock`: the wait is over.
    match until.duration_since(clock) {
        Err(_) => WaitLeft::Over,
        Ok(left) if left > LONGEST_REFUSAL_WAIT => WaitLeft::TooLong(left),
        Ok(left) => WaitLeft::For(left),
    }
}

#[cfg(test)]
mod tests;

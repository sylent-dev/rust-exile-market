use std::fs;

use super::*;
use crate::files::TestDirectory;
use crate::trade::fixtures::{assert_about, leave_file};

/// The file of the waits of these tests.
const FILE: &str = "wait.json";

/// The wait of an Exile Market launched with the cache directory `directory`.
fn launched_with(directory: &TestDirectory) -> KeptWait {
    KeptWait::kept_in(Some(directory.0.clone()), FILE)
}

#[test]
fn a_wait_is_kept_for_the_next_launch() {
    let directory = TestDirectory::new("wait-kept");
    let now = Instant::now();
    assert_eq!(launched_with(&directory).until(now), None);

    launched_with(&directory).extend(now + Duration::from_mins(30));

    let next_launch = launched_with(&directory);
    assert_about(next_launch.until(now), now + Duration::from_mins(30));
}

#[test]
fn a_shorter_wait_doesnt_replace_the_wait_kept() {
    let directory = TestDirectory::new("wait-shorter");
    let now = Instant::now();
    let mut wait = launched_with(&directory);

    wait.extend(now + Duration::from_mins(30));
    wait.extend(now + Duration::from_mins(5));

    assert_eq!(wait.until(now), Some(now + Duration::from_mins(30)));
    let next_launch = launched_with(&directory);
    assert_about(next_launch.until(now), now + Duration::from_mins(30));
}

#[test]
fn a_wait_kept_is_extended_by_a_longer_one_only() {
    let directory = TestDirectory::new("wait-extended");
    let now = Instant::now();
    launched_with(&directory).extend(now + Duration::from_mins(30));
    let mut wait = launched_with(&directory);

    wait.extend(now + Duration::from_mins(5));
    assert_about(wait.until(now), now + Duration::from_mins(30));

    wait.extend(now + Duration::from_hours(2));
    assert_eq!(wait.until(now), Some(now + Duration::from_hours(2)));
    let next_launch = launched_with(&directory);
    assert_about(next_launch.until(now), now + Duration::from_hours(2));
}

#[test]
fn a_wait_that_cant_be_kept_still_holds_until_the_application_closes() {
    let directory = TestDirectory::new("wait-unwritable");
    fs::create_dir_all(&directory.0).expect("a directory");
    // A file has the name of the cache directory: nothing can be written in it.
    let blocked = directory.0.join("blocked");
    fs::write(&blocked, "").expect("a file");
    let now = Instant::now();

    for mut wait in [
        KeptWait::kept_in(Some(blocked.clone()), FILE),
        KeptWait::kept_in(None, FILE),
    ] {
        assert_eq!(wait.until(now), None);

        wait.extend(now + Duration::from_mins(30));

        assert_eq!(
            wait.until_read_again(now),
            Some(now + Duration::from_mins(30))
        );
    }
    // Nothing was kept: the file is still a file, with no directory in its place.
    assert!(blocked.is_file());
}

/// The security audit of v0.2.1 (2026-11-21): two Exile Market at once, each launched
/// before the refusal of the other, read the file at their launch only.
#[test]
fn the_wait_of_another_exile_market_is_read_again_before_a_request() {
    let directory = TestDirectory::new("wait-other");
    let now = Instant::now();
    let mut wait = launched_with(&directory);
    let mut other = launched_with(&directory);

    other.extend(now + Duration::from_mins(30));

    assert_about(wait.until_read_again(now), now + Duration::from_mins(30));
    // Known from then on, as a wait of its own.
    assert_about(wait.until(now), now + Duration::from_mins(30));
}

#[test]
fn a_shorter_wait_doesnt_replace_the_wait_of_another_exile_market() {
    let directory = TestDirectory::new("wait-other-shorter");
    let now = Instant::now();
    let mut wait = launched_with(&directory);
    let mut other = launched_with(&directory);
    other.extend(now + Duration::from_mins(30));

    wait.extend(now + Duration::from_mins(5));

    assert_about(wait.until(now), now + Duration::from_mins(30));
    let next_launch = launched_with(&directory);
    assert_about(next_launch.until(now), now + Duration::from_mins(30));
}

#[test]
fn a_longer_wait_replaces_the_wait_of_another_exile_market() {
    let directory = TestDirectory::new("wait-other-longer");
    let now = Instant::now();
    let mut wait = launched_with(&directory);
    let mut other = launched_with(&directory);
    other.extend(now + Duration::from_mins(5));

    wait.extend(now + Duration::from_mins(30));

    assert_about(other.until_read_again(now), now + Duration::from_mins(30));
}

/// Its time, read from the file on the other clock, is a moment later each time.
#[test]
fn the_file_it_wrote_doesnt_move_the_wait_known() {
    let directory = TestDirectory::new("wait-own-file");
    let now = Instant::now();
    let until = now + Duration::from_mins(30);
    let mut wait = launched_with(&directory);

    wait.extend(until);

    assert_eq!(wait.until_read_again(now), Some(until));
    assert_eq!(wait.until_read_again(now), Some(until));
}

/// Writes in `directory` the file of a wait that ends in `left`, whatever it kept: as an
/// Exile Market of a version that didn't read the file before writing it.
fn overwrite_file(directory: &TestDirectory, left: Duration) {
    let until = SystemTime::now() + left;
    files::write_versioned_json(&directory.0, FILE, VERSION, &KeptEnd { until }).expect("a file");
}

#[test]
fn a_file_that_tells_a_shorter_wait_or_none_ends_no_wait_known() {
    let directory = TestDirectory::new("wait-file-shorter");
    let now = Instant::now();
    let until = now + Duration::from_mins(30);
    let mut wait = launched_with(&directory);
    wait.extend(until);

    overwrite_file(&directory, Duration::from_mins(5));
    assert_eq!(wait.until_read_again(now), Some(until));

    fs::remove_file(directory.0.join(FILE)).expect("a file to remove");
    assert_eq!(wait.until_read_again(now), Some(until));

    fs::write(directory.0.join(FILE), "not JSON").expect("a file");
    assert_eq!(wait.until_read_again(now), Some(until));
}

/// A wait written, then a longer one, then the first again: each change of the file is
/// read, and the file read last doesn't hide the one before.
#[test]
fn each_change_of_the_file_is_read_and_the_longest_wait_stays() {
    let directory = TestDirectory::new("wait-file-changes");
    let now = Instant::now();
    let mut wait = launched_with(&directory);

    overwrite_file(&directory, Duration::from_mins(5));
    assert_about(wait.until_read_again(now), now + Duration::from_mins(5));
    overwrite_file(&directory, Duration::from_hours(2));
    assert_about(wait.until_read_again(now), now + Duration::from_hours(2));
    overwrite_file(&directory, Duration::from_mins(5));
    assert_about(wait.until_read_again(now), now + Duration::from_hours(2));
}

/// The time of a clock set back, or of a file written by hand, in the file of another
/// Exile Market: ignored as at the launch, and the wait it writes next is read.
#[test]
fn a_wait_too_long_in_the_file_is_ignored_and_the_next_one_is_read() {
    let directory = TestDirectory::new("wait-file-too-long");
    let now = Instant::now();
    let mut wait = launched_with(&directory);

    overwrite_file(&directory, LONGEST_REFUSAL_WAIT + Duration::from_mins(1));
    assert_eq!(wait.until_read_again(now), None);
    overwrite_file(&directory, Duration::from_mins(30));
    assert_about(wait.until_read_again(now), now + Duration::from_mins(30));
}

/// A change of the shape of the file without a new version would lose the wait under way
/// at an update of the application.
#[test]
fn the_file_of_the_version_is_read_as_a_launch_wrote_it() {
    let directory = TestDirectory::new("wait-version");
    let now = Instant::now();
    leave_file(&directory, FILE, VERSION);

    let wait = launched_with(&directory);

    assert_about(wait.until(now), now + Duration::from_mins(30));
}

#[test]
fn the_file_of_another_version_keeps_no_wait() {
    let directory = TestDirectory::new("wait-other-version");
    leave_file(&directory, FILE, VERSION + 1);

    assert_eq!(launched_with(&directory).until(Instant::now()), None);
}

/// A time of the clock of the system, as a launch reads it.
fn clock() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_795_000_000)
}

#[test]
fn a_wait_kept_lasts_what_is_left_of_it_at_the_launch() {
    let left = Duration::from_mins(5);

    assert_eq!(wait_left(clock() + left, clock()), WaitLeft::For(left));
}

#[test]
fn a_wait_whose_end_is_past_is_told_over() {
    assert_eq!(
        wait_left(clock() - Duration::from_secs(1), clock()),
        WaitLeft::Over
    );
    assert_eq!(wait_left(SystemTime::UNIX_EPOCH, clock()), WaitLeft::Over);
}

#[test]
fn a_wait_longer_than_a_refusal_asks_is_told_too_long() {
    let longest = clock() + LONGEST_REFUSAL_WAIT;

    let second = Duration::from_secs(1);
    let year = Duration::from_hours(24 * 365);

    assert_eq!(
        wait_left(longest, clock()),
        WaitLeft::For(LONGEST_REFUSAL_WAIT)
    );
    assert_eq!(
        wait_left(longest + second, clock()),
        WaitLeft::TooLong(LONGEST_REFUSAL_WAIT + second)
    );
    assert_eq!(wait_left(clock() + year, clock()), WaitLeft::TooLong(year));
}

#[test]
fn a_file_that_cant_be_read_keeps_no_wait_and_is_written_again() {
    let directory = TestDirectory::new("wait-unreadable");
    fs::create_dir_all(&directory.0).expect("a directory");
    for unreadable in [
        "",
        "not JSON",
        r#"{"version": 1, "value": {"until": "tomorrow"}}"#,
        r#"{"version": 1, "value": {"until": {"secs_since_epoch": 18446744073709551615, "nanos_since_epoch": 4294967295}}}"#,
    ] {
        fs::write(directory.0.join(FILE), unreadable).expect("a file");
        let now = Instant::now();

        let mut wait = launched_with(&directory);
        assert_eq!(wait.until(now), None, "{unreadable}");

        wait.extend(now + Duration::from_mins(30));
        let next_launch = launched_with(&directory);
        assert_about(next_launch.until(now), now + Duration::from_mins(30));
    }
}

/// A file that can't be read stays so until a refusal writes it again: without the
/// mark, each request would write the same line to the log.
#[test]
fn a_file_that_cant_be_read_is_logged_once_and_again_after_it_was_read() {
    let directory = TestDirectory::new("wait-unreadable-logged");
    fs::create_dir_all(&directory.0).expect("a directory");
    fs::write(directory.0.join(FILE), "not JSON").expect("a file");
    let now = Instant::now();

    let mut wait = launched_with(&directory);
    assert!(wait.has_logged_unreadable);
    assert_eq!(wait.until_read_again(now), None);
    assert!(
        wait.has_logged_unreadable,
        "still unreadable, already logged"
    );

    wait.extend(now + Duration::from_mins(30));
    assert_eq!(
        wait.until_read_again(now),
        Some(now + Duration::from_mins(30))
    );
    assert!(
        !wait.has_logged_unreadable,
        "read again: the next time is logged"
    );

    let break_file = || fs::write(directory.0.join(FILE), "not JSON").expect("a file");
    break_file();
    assert_eq!(
        wait.until_read_again(now),
        Some(now + Duration::from_mins(30))
    );
    assert!(wait.has_logged_unreadable);

    // A file gone is read too: one that can't be read after it is a new event.
    fs::remove_file(directory.0.join(FILE)).expect("a file to remove");
    assert_eq!(
        wait.until_read_again(now),
        Some(now + Duration::from_mins(30))
    );
    assert!(
        !wait.has_logged_unreadable,
        "no file: the next time is logged"
    );
    break_file();
    assert_eq!(
        wait.until_read_again(now),
        Some(now + Duration::from_mins(30))
    );
    assert!(wait.has_logged_unreadable);
}

#[test]
fn a_wait_over_or_too_long_in_the_file_is_ignored_at_the_launch() {
    let directory = TestDirectory::new("wait-ignored");
    let now = SystemTime::now();
    for until in [
        now - Duration::from_secs(1),
        now + LONGEST_REFUSAL_WAIT + Duration::from_mins(1),
    ] {
        files::write_versioned_json(&directory.0, FILE, VERSION, &KeptEnd { until })
            .expect("a file");

        let wait = launched_with(&directory);

        assert_eq!(wait.until(Instant::now()), None, "{until:?}");
    }
}

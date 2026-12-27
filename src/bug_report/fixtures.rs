//! The report that the tests of its preview draw, built here since `Report::with_previous` is
//! private to the bug report.

use super::{Report, short_lines};

/// A report whose two logs are of one line each, "Log of this session" and "Log of the previous
/// one", the log of this session chosen: the previous one ended by closing.
pub fn report_of_two_sessions() -> Report {
    let log = |text| short_lines(&format!("2026-11-04T18:51:09.7+01:00 [INFO] {text}"), None);
    Report::new(
        "Exile Market 0.1.0".to_owned(),
        None,
        Some(log("Log of this session")),
    )
    .with_previous(log("Log of the previous one"), false)
}

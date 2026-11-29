use super::*;
use crate::trade::fixtures::{policy_headers, rule_headers};

pub(super) const SECOND: Duration = Duration::from_secs(1);

/// A request answered at once, with the limits.
pub(super) fn hit(time: Instant) -> Hit {
    Hit {
        sent: time,
        answered: time,
        counted: true,
    }
}

/// The headers of a search answer, measured on 2026-10-26, with the hits `state`.
pub(super) fn search_headers(state: &str) -> LimitHeaders {
    policy_headers(
        "trade-search-request-limit",
        "5:10:60,15:60:300,30:300:1800,600:21600:3600",
        state,
    )
}

#[test]
fn before_any_answer_no_limit_is_known() {
    let mut limits = Limits::default();
    let now = Instant::now();
    for _ in 0..10 {
        limits.count_request(Policy::Search, hit(now));
    }

    assert_eq!(limits.ready_at(Policy::Search, now), now);
}

#[test]
fn a_full_window_waits_until_its_oldest_request_leaves_it() {
    let mut limits = Limits::default();
    let start = Instant::now();
    for second in 0..5 {
        let now = start + second * SECOND;
        limits.count_request(Policy::Search, hit(now));
        let state = format!("{}:10:0,{0}:60:0,{0}:300:0,{0}:21600:0", second + 1);
        limits.read_answer(Policy::Search, &search_headers(&state), now);
    }
    let now = start + 4 * SECOND;

    // 5 per 10 s: the first request, at 0 s, leaves the window at 10 s.
    assert_eq!(
        limits.ready_at(Policy::Search, now),
        start + 10 * SECOND + MARGIN
    );
    // The other policies have their own limits.
    assert_eq!(limits.ready_at(Policy::Fetch, now), now);
}

#[test]
fn the_hits_of_another_tool_on_the_same_address_count() {
    let mut limits = Limits::default();
    let start = Instant::now();
    limits.count_request(Policy::Search, hit(start));
    let now = start + 2 * SECOND;

    // A browser made 14 searches in the last minute, told at 2 s.
    limits.read_answer(
        Policy::Search,
        &search_headers("1:10:0,15:60:0,15:300:0,15:21600:0"),
        now,
    );

    // The window is full; ours, the oldest, leaves it first.
    assert_eq!(
        limits.ready_at(Policy::Search, now),
        start + 60 * SECOND + MARGIN
    );
}

#[test]
fn the_hits_counted_before_ours_leave_the_window_first() {
    let mut limits = Limits::default();
    let start = Instant::now();
    limits.read_answer(
        Policy::Fetch,
        &policy_headers("trade-fetch-request-limit", "3:10:10", "1:10:0"),
        start,
    );
    limits.count_request(Policy::Fetch, hit(start + SECOND));
    limits.count_request(Policy::Fetch, hit(start + 2 * SECOND));

    // Another tool at 0 s, then ours at 1 s and 2 s: the one at 0 s leaves first.
    assert_eq!(
        limits.ready_at(Policy::Fetch, start + 3 * SECOND),
        start + 10 * SECOND + MARGIN
    );
}

/// Ours of 0 s, two hits of another tool told at 1 s, then three of ours the trade site never
/// answered: 6 hits for 3, the fourth to leave is ours of 2 s.
#[test]
fn the_requests_sent_since_the_limits_were_told_leave_after_the_hits_of_another_tool() {
    let mut limits = Limits::default();
    let start = Instant::now();
    limits.count_request(Policy::Fetch, hit(start));
    limits.read_answer(
        Policy::Fetch,
        &policy_headers("trade-fetch-request-limit", "3:10:10", "3:10:0"),
        start + SECOND,
    );
    for second in 2..=4 {
        let failed = start + second * SECOND;
        limits.count_request(
            Policy::Fetch,
            Hit {
                sent: failed,
                answered: failed,
                counted: false,
            },
        );
    }

    assert_eq!(
        limits.ready_at(Policy::Fetch, start + 5 * SECOND),
        start + 12 * SECOND + MARGIN
    );
}

#[test]
fn a_huge_count_of_hits_waits_without_failing() {
    let mut limits = Limits::default();
    let now = Instant::now();

    limits.read_answer(
        Policy::Search,
        &policy_headers(
            "trade-search-request-limit",
            "5:10:60",
            "18446744073709551615:10:0",
        ),
        now,
    );

    assert_eq!(
        limits.ready_at(Policy::Search, now),
        now + 10 * SECOND + MARGIN
    );
}

#[test]
fn a_window_of_no_request_allows_none_during_its_period() {
    let mut limits = Limits::default();
    let now = Instant::now();

    limits.read_answer(
        Policy::Search,
        &policy_headers("trade-search-request-limit", "0:10:60", "0:10:0"),
        now,
    );

    assert_eq!(
        limits.ready_at(Policy::Search, now),
        now + 10 * SECOND + MARGIN
    );
    // Not longer: no request would bring new limits.
    let later = now + 12 * SECOND;
    assert_eq!(limits.ready_at(Policy::Search, later), later);
}

#[test]
fn a_request_the_trade_site_no_longer_counts_doesnt_hide_the_hits_of_another_tool() {
    let mut limits = Limits::default();
    let start = Instant::now();
    let tenth = Duration::from_millis(100);
    let fetch = |state| policy_headers("trade-fetch-request-limit", "5:10:10", state);
    // Ours, received at 0 s, answered at 0.5 s.
    limits.count_request(
        Policy::Fetch,
        Hit {
            sent: start,
            answered: start + 5 * tenth,
            counted: true,
        },
    );
    limits.read_answer(Policy::Fetch, &fetch("1:10:0"), start + 5 * tenth);
    // A browser makes 4 requests at 9 s; ours at 10.2 s, answered at 10.4 s: 5 of 5,
    // since the trade site no longer counts the first one.
    limits.count_request(
        Policy::Fetch,
        Hit {
            sent: start + 102 * tenth,
            answered: start + 104 * tenth,
            counted: true,
        },
    );
    limits.read_answer(Policy::Fetch, &fetch("5:10:0"), start + 104 * tenth);

    let now = start + 106 * tenth;
    assert!(limits.ready_at(Policy::Fetch, now) > now);
}

#[test]
fn a_request_that_didnt_reach_the_trade_site_doesnt_hide_the_hits_of_another_tool() {
    let mut limits = Limits::default();
    let start = Instant::now();
    let fetch = |state| policy_headers("trade-fetch-request-limit", "5:10:10", state);
    // A request that failed without an answer, at 0 s.
    limits.count_request(
        Policy::Fetch,
        Hit {
            sent: start,
            answered: start,
            counted: false,
        },
    );
    // A browser makes 4 requests at 1 s; ours at 2 s: 5 of 5.
    limits.count_request(Policy::Fetch, hit(start + 2 * SECOND));
    limits.read_answer(Policy::Fetch, &fetch("5:10:0"), start + 2 * SECOND);

    // The failed one leaves the window at 11 s; the trade site still counts 5 then.
    let now = start + 11 * SECOND + MARGIN + Duration::from_millis(100);
    assert!(limits.ready_at(Policy::Fetch, now) > now);
}

#[test]
fn the_time_told_doesnt_come_sooner_when_asked_again() {
    let mut limits = Limits::default();
    let start = Instant::now();
    for second in 0..5 {
        let now = start + second * SECOND;
        limits.count_request(Policy::Search, hit(now));
        let state = format!("{}:10:0,{0}:60:0,{0}:300:0,{0}:21600:0", second + 1);
        limits.read_answer(Policy::Search, &search_headers(&state), now);
    }
    let told = limits.ready_at(Policy::Search, start + 4 * SECOND);

    for tenths in 41..110 {
        let now = start + Duration::from_millis(tenths * 100);
        assert_eq!(limits.ready_at(Policy::Search, now), told, "{tenths}");
    }
    assert_eq!(limits.ready_at(Policy::Search, told), told);
}

#[test]
fn a_restriction_applies_even_beside_a_rule_that_cant_be_read() {
    let mut limits = Limits::default();
    let now = Instant::now();
    let mut headers = search_headers("6:10:60,6:60:0,6:300:0,6:21600:0");
    headers
        .rules
        .push(rule_headers("Account", "2:30:60", "two"));

    limits.read_answer(Policy::Search, &headers, now);

    assert_eq!(
        limits.ready_at(Policy::Search, now),
        now + 60 * SECOND + MARGIN
    );
}

/// One rule that can't be read puts the whole answer in doubt: the windows of the rule
/// beside it, which can be read, don't replace the ones known, whichever comes first.
#[test]
fn a_rule_that_cant_be_read_keeps_the_windows_known_beside_one_that_can() {
    let now = Instant::now();
    let full = policy_headers("trade-search-request-limit", "5:10:60", "5:10:0");
    let readable = rule_headers("Ip", "5:10:60", "0:10:0");
    let unreadable = rule_headers("Account", "2:30:60", "two");
    for rules in [
        vec![readable.clone(), unreadable.clone()],
        vec![unreadable, readable],
    ] {
        let mut limits = Limits::default();
        limits.read_answer(Policy::Search, &full, now);

        let partly = LimitHeaders {
            rules,
            ..full.clone()
        };
        limits.read_answer(Policy::Search, &partly, now);

        assert_eq!(
            limits.ready_at(Policy::Search, now),
            now + 10 * SECOND + MARGIN,
            "{partly:?}"
        );
    }
}

#[test]
fn the_restriction_of_a_rule_that_cant_be_read_applies() {
    let mut limits = Limits::default();
    let now = Instant::now();

    // Its limits can't be read, its state can.
    limits.read_answer(
        Policy::Search,
        &policy_headers("trade-search-request-limit", "five", "6:10:60"),
        now,
    );

    assert_eq!(
        limits.ready_at(Policy::Search, now),
        now + 60 * SECOND + MARGIN
    );
}

#[test]
fn every_rule_of_an_answer_counts() {
    let mut limits = Limits::default();
    let now = Instant::now();
    let mut headers = search_headers("1:10:0,1:60:0,1:300:0,1:21600:0");
    headers
        .rules
        .push(rule_headers("Account", "2:30:60", "2:30:0"));

    limits.read_answer(Policy::Search, &headers, now);

    assert_eq!(
        limits.ready_at(Policy::Search, now),
        now + 30 * SECOND + MARGIN
    );
}

#[test]
fn a_restriction_told_by_the_trade_site_waits_its_whole_time() {
    let mut limits = Limits::default();
    let now = Instant::now();

    limits.read_answer(
        Policy::Search,
        &search_headers("6:10:60,6:60:0,6:300:0,6:21600:0"),
        now,
    );

    assert_eq!(
        limits.ready_at(Policy::Search, now),
        now + 60 * SECOND + MARGIN
    );
}

/// The wait every request of the application shares, and the next launch reads: a restriction
/// longer than the delay was only kept by the policy of the request refused (security audit
/// of 2026-11-10, finding 9).
#[test]
fn the_wait_of_a_refusal_is_its_delay_or_a_longer_restriction() {
    let asked = |retry_after: Option<&str>, state: &str| {
        let mut headers = search_headers(state);
        headers.retry_after = retry_after.map(str::to_owned);
        refusal_wait(&headers)
    };

    let unrestricted = "1:10:0,1:60:0,1:300:0,1:21600:0";
    assert_eq!(asked(Some("300"), unrestricted), 300 * SECOND + MARGIN);
    // Without the header, a minute, with or without limits.
    assert_eq!(asked(None, unrestricted), DEFAULT_RETRY_AFTER + MARGIN);
    assert_eq!(
        refusal_wait(&LimitHeaders::default()),
        Duration::from_mins(1) + MARGIN
    );
    // The longest restriction of the windows, when longer than the delay only.
    let restricted = "6:10:60,16:60:300,16:300:0,16:21600:0";
    assert_eq!(asked(Some("60"), restricted), 300 * SECOND + MARGIN);
    assert_eq!(asked(None, restricted), 300 * SECOND + MARGIN);
    assert_eq!(asked(Some("600"), restricted), 600 * SECOND + MARGIN);
    // The restriction of a second rule.
    let mut two_rules = search_headers(unrestricted);
    two_rules
        .rules
        .push(rule_headers("Account", "2:30:60", "3:30:600"));
    assert_eq!(refusal_wait(&two_rules), 600 * SECOND + MARGIN);
    // A day at most (`specs.md`, Local files), whichever header asks more.
    assert_eq!(LONGEST_REFUSAL_WAIT, Duration::from_hours(24) + MARGIN);
    assert_eq!(asked(Some("999999"), unrestricted), LONGEST_REFUSAL_WAIT);
    assert_eq!(
        asked(Some("60"), "6:10:999999,1:60:0,1:300:0,1:21600:0"),
        LONGEST_REFUSAL_WAIT
    );
    // The restriction of a rule whose windows can't be read.
    let mut unreadable = policy_headers("trade-search-request-limit", "five", "6:10:300");
    unreadable.retry_after = Some("60".to_owned());
    assert_eq!(refusal_wait(&unreadable), 300 * SECOND + MARGIN);
}

#[test]
fn the_policy_named_by_the_answer_is_the_one_updated() {
    let mut limits = Limits::default();
    let now = Instant::now();

    // A full exchange window, in an answer to what was thought a search.
    let headers = policy_headers("trade-exchange-request-limit", "5:15:60", "5:15:0");
    limits.read_answer(Policy::Search, &headers, now);

    assert_eq!(limits.ready_at(Policy::Search, now), now);
    assert_eq!(
        limits.ready_at(Policy::Exchange, now),
        now + 15 * SECOND + MARGIN
    );
}

/// A policy renamed by the trade site, or none named: its limits count for the request that
/// was sent, here a fetch, neither the first policy nor the one of the name.
#[test]
fn the_limits_of_a_policy_the_application_doesnt_know_count_for_the_request_sent() {
    let renamed = policy_headers("trade2-search-request-limit", "5:10:60", "5:10:0");
    let unnamed = LimitHeaders {
        policy: None,
        ..renamed.clone()
    };
    for told in [renamed, unnamed] {
        let mut limits = Limits::default();
        let now = Instant::now();

        limits.read_answer(Policy::Fetch, &told, now);

        assert_eq!(
            limits.ready_at(Policy::Fetch, now),
            now + 10 * SECOND + MARGIN,
            "{told:?}"
        );
        assert_eq!(limits.ready_at(Policy::Search, now), now, "{told:?}");
        assert_eq!(limits.ready_at(Policy::Exchange, now), now, "{told:?}");
    }
}

/// An error page tells no limit at all: neither a policy nor a rule.
#[test]
fn an_answer_without_limits_keeps_the_ones_known() {
    let mut limits = Limits::default();
    let now = Instant::now();
    let told = policy_headers("trade-search-request-limit", "5:10:60", "5:10:0");
    limits.read_answer(Policy::Search, &told, now);

    limits.read_answer(Policy::Search, &LimitHeaders::default(), now);

    assert_eq!(
        limits.ready_at(Policy::Search, now),
        now + 10 * SECOND + MARGIN
    );
}

#[test]
fn limits_partly_unreadable_keep_the_ones_known() {
    let now = Instant::now();
    let full = "5:10:0,5:60:0,5:300:0,5:21600:0";
    for state in [
        // A window that can't be read, among others.
        "1:10:0,five:60:0,1:300:0,1:21600:0",
        // A window of the limits missing in the state.
        "1:10:0,1:60:0",
        // A window of another period.
        "1:10:0,1:60:0,1:301:0,1:21600:0",
        // A rule whose headers are missing.
        "",
    ] {
        let mut limits = Limits::default();
        limits.read_answer(Policy::Search, &search_headers(full), now);

        limits.read_answer(Policy::Search, &search_headers(state), now);

        assert!(limits.ready_at(Policy::Search, now) > now, "{state:?}");
    }
}

/// Headers that changed their form would write the same line at every answer, and fill the
/// last lines of the log a bug report sends: the log says each once, and never again in the
/// launch, whatever is read since.
#[test]
fn an_unknown_policy_and_a_rule_that_cant_be_read_are_each_logged_once() {
    const POLICY: &str = "trade2-search-request-limit";
    let now = Instant::now();
    let read = search_headers("1:10:0,1:60:0,1:300:0,1:21600:0");
    let renamed = policy_headers(POLICY, "5:10:60", "1:10:0");
    let rule = rule_headers("Ip", "5:10:60", "1:10:0,1:60:0");
    let unreadable = LimitHeaders {
        rules: vec![rule.clone()],
        ..read.clone()
    };
    // The lines still to log after the answers `answered`.
    let lines_left = |answered: &[&LimitHeaders]| {
        let mut limits = Limits::default();
        for headers in answered {
            limits.read_answer(Policy::Search, headers, now);
        }
        (
            limits.note_unknown_policy(POLICY),
            limits.note_unreadable_rule(&rule),
        )
    };
    let policy_line = Some(format!("Unknown policy of the trade site: {POLICY}"));
    let rule_line = Some(
        "Unexpected limits of the trade site, the known ones are kept: Ip 5:10:60 / 1:10:0,1:60:0"
            .to_owned(),
    );

    assert_eq!(
        lines_left(&[&read, &LimitHeaders::default()]),
        (policy_line.clone(), rule_line.clone()),
        "limits read, then none told: nothing was logged"
    );
    assert_eq!(lines_left(&[&renamed]), (None, rule_line));
    assert_eq!(lines_left(&[&unreadable]), (policy_line, None));
    assert_eq!(lines_left(&[&renamed, &unreadable, &read]), (None, None));
    assert_eq!(lines_left(&[&unreadable, &renamed, &read]), (None, None));
}

/// What the bug report tells: the first of each case, as the log wrote it, and nothing while
/// every answer is read.
#[test]
fn the_first_policy_unknown_and_the_first_rule_unread_are_kept_for_the_bug_report() {
    let mut limits = Limits::default();
    let now = Instant::now();
    limits.read_answer(
        Policy::Search,
        &search_headers("1:10:0,1:60:0,1:300:0,1:21600:0"),
        now,
    );
    assert_eq!(limits.unread(), &UnreadLimits::default());

    for (policy, state) in [
        ("trade2-search-request-limit", "1:10:0,1:60:0"),
        ("trade3-search-request-limit", "1:10:0,1:60:0,1:300:0"),
    ] {
        let headers = policy_headers(policy, "5:10:60", state);
        limits.read_answer(Policy::Search, &headers, now);
    }

    assert_eq!(
        limits.unread(),
        &UnreadLimits {
            unknown_policy: Some("trade2-search-request-limit".to_owned()),
            unreadable_rule: Some("Ip 5:10:60 / 1:10:0,1:60:0".to_owned()),
            has_answer_without_limits: false,
        }
    );
}

/// A text of the trade site can fill neither the log nor the summary of a bug report, which
/// its address sends whole: each one is noted cut, as the log writes it.
#[test]
fn the_policy_and_the_rule_noted_are_cut_when_long() {
    let long = "9".repeat(300);
    let cut = format!("{}…", "9".repeat(200));
    let headers = LimitHeaders {
        policy: Some(long.clone()),
        rules: vec![rule_headers(&long, &long, &long)],
        retry_after: None,
    };
    let mut limits = Limits::default();

    limits.read_answer(Policy::Search, &headers, Instant::now());

    assert_eq!(
        limits.unread(),
        &UnreadLimits {
            unknown_policy: Some(cut.clone()),
            unreadable_rule: Some(format!("{cut} {cut} / {cut}")),
            has_answer_without_limits: false,
        }
    );
}

/// A success without limits is the client's to tell: noted once, its line given once.
#[test]
fn an_answer_without_limits_is_noted_and_logged_once() {
    let mut limits = Limits::default();

    assert_eq!(
        limits.note_answer_without_limits(),
        Some("Trade site: an answer told no limits, the known ones are kept")
    );
    assert_eq!(limits.note_answer_without_limits(), None);
    assert_eq!(
        limits.unread(),
        &UnreadLimits {
            has_answer_without_limits: true,
            ..UnreadLimits::default()
        }
    );
}

#[test]
fn the_numbers_of_a_rule_are_read() {
    assert_eq!(triple("5:10:60"), Some((5, 10, 60)));
    assert_eq!(triple(" 1:21600:0"), Some((1, 21600, 0)));
    assert_eq!(triple("5:10"), None);
    assert_eq!(triple("5:10:60:1"), None);
    assert_eq!(triple("a:10:60"), None);
}

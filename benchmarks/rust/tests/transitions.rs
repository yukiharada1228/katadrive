//! Unit tests: one case per row of the transition table (T-001..T-069),
//! grouped into one test per requirement ID.
//!
//! Test layer: unit (requirement-linked, row level). The expected values
//! below were written by hand from `docs/requirements/lighting.md` and the
//! transition table. The table file itself is read only to (a) check that
//! every row has exactly one case here, (b) check that the hand-written kind
//! and reason agree with the table, and (c) find the rows that refine each
//! requirement ID. It is not used to compute expected states or commands.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use baseline_b::{Command, DecisionKind as K, Event as E, Reason as R, State, decide};
use common::{FAILED, NO_RESPONSE, auto, manual, off, pend, set, st};

/// Expected next state: unchanged, or the given state.
enum After {
    Same,
    Is(State),
}

struct Case {
    row: &'static str,
    before: State,
    event: E,
    kind: K,
    reason: R,
    command: Command,
    after: After,
}

const NC: Command = Command::NoChange;

#[allow(clippy::too_many_lines)] // one entry per table row
#[rustfmt::skip] // keep one table row per line
fn cases() -> Vec<Case> {
    use After::{Is, Same};
    // Base states (lighting.md §4). Lux 200 gives auto brightness 32 and
    // lux 300 gives 38 (§5.2).
    let off0 = st(baseline_b::Mode::Off, None, None, None, 1);
    let off_confirmed = st(baseline_b::Mode::Off, Some(0), None, Some(300), 5);
    let off_pending = st(baseline_b::Mode::Off, None, pend(4, 0), None, 5);
    let man = st(manual(30), Some(30), None, Some(200), 5);
    let man_p = st(manual(30), Some(10), pend(4, 30), Some(200), 5);
    let au = st(auto(32), Some(32), None, Some(200), 5);
    let au_p = st(auto(38), Some(20), pend(4, 32), Some(300), 5);
    let f_unknown = st(FAILED, None, None, Some(200), 6);
    let f_pending = st(FAILED, None, pend(5, 0), Some(200), 6);
    let f_recovered = st(NO_RESPONSE, Some(0), None, None, 6);
    let m_off = baseline_b::Mode::Off;

    let c = |row, before, event, kind, reason, command, after| Case {
        row,
        before,
        event,
        kind,
        reason,
        command,
        after,
    };
    vec![
        // ---- OFF
        c("T-001", off0, E::ReqOff, K::Accepted, R::Ok, off(1), Is(st(m_off, None, pend(1, 0), None, 2))),
        c("T-002", off0, E::ReqManual(101), K::Error, R::InvalidBrightness, NC, Same),
        c("T-003", off0, E::ReqManual(40), K::Accepted, R::Ok, set(1, 40), Is(st(manual(40), None, pend(1, 40), None, 2))),
        c("T-004", off0, E::ReqAuto, K::Accepted, R::Ok, set(1, 20), Is(st(auto(20), None, pend(1, 20), None, 2))),
        c("T-005", off0, E::Sample(100_001), K::Error, R::InvalidSample, NC, Same),
        c("T-006", off0, E::Sample(500), K::Accepted, R::Ok, NC, Is(st(m_off, None, None, Some(500), 1))),
        c("T-007", off_confirmed, E::InputTimeout, K::SafeSide, R::InputTimeoutSafeOff, NC, Is(st(m_off, Some(0), None, None, 5))),
        c("T-008", off_pending, E::AckOk(0), K::Error, R::InvalidCommandId, NC, Same),
        c("T-009", off_pending, E::AckOk(4), K::Accepted, R::AckConfirmed, NC, Is(st(m_off, Some(0), None, None, 5))),
        c("T-010", off_pending, E::AckOk(3), K::Ignored, R::StaleOrDuplicateAck, NC, Same),
        c("T-011", off_pending, E::AckFail(65_536), K::Error, R::InvalidCommandId, NC, Same),
        c("T-012", off_pending, E::AckFail(4), K::SafeSide, R::ActuatorFailed, off(5), Is(st(FAILED, None, pend(5, 0), None, 6))),
        c("T-013", off_pending, E::AckFail(3), K::Ignored, R::StaleOrDuplicateAck, NC, Same),
        c("T-014", off_pending, E::AckTimeout(0), K::Error, R::InvalidCommandId, NC, Same),
        c("T-015", off_pending, E::AckTimeout(4), K::SafeSide, R::ActuatorNoResponse, off(5), Is(st(NO_RESPONSE, None, pend(5, 0), None, 6))),
        c("T-016", off_pending, E::AckTimeout(3), K::Ignored, R::StaleAckTimeout, NC, Same),
        c("T-017", off0, E::Reset, K::Ignored, R::NotInFault, NC, Same),
        // ---- MANUAL
        c("T-018", man, E::ReqOff, K::Accepted, R::Ok, off(5), Is(st(m_off, Some(30), pend(5, 0), Some(200), 6))),
        c("T-019", man, E::ReqManual(255), K::Error, R::InvalidBrightness, NC, Same),
        c("T-020", man, E::ReqManual(70), K::Accepted, R::Ok, set(5, 70), Is(st(manual(70), Some(30), pend(5, 70), Some(200), 6))),
        c("T-021", man, E::ReqAuto, K::Accepted, R::Ok, set(5, 32), Is(st(auto(32), Some(30), pend(5, 32), Some(200), 6))),
        c("T-022", man, E::Sample(200_000), K::Error, R::InvalidSample, NC, Same),
        c("T-023", man, E::Sample(900), K::Accepted, R::Ok, NC, Is(st(manual(30), Some(30), None, Some(900), 5))),
        c("T-024", man_p, E::InputTimeout, K::SafeSide, R::InputTimeoutSafeOff, NC, Is(st(m_off, Some(10), pend(4, 30), None, 5))),
        c("T-025", man_p, E::AckOk(70_000), K::Error, R::InvalidCommandId, NC, Same),
        c("T-026", man_p, E::AckOk(4), K::Accepted, R::AckConfirmed, NC, Is(st(manual(30), Some(30), None, Some(200), 5))),
        c("T-027", man_p, E::AckOk(3), K::Ignored, R::StaleOrDuplicateAck, NC, Same),
        c("T-028", man_p, E::AckFail(0), K::Error, R::InvalidCommandId, NC, Same),
        c("T-029", man_p, E::AckFail(4), K::SafeSide, R::ActuatorFailed, off(5), Is(st(FAILED, None, pend(5, 0), Some(200), 6))),
        c("T-030", man_p, E::AckFail(5), K::Ignored, R::StaleOrDuplicateAck, NC, Same),
        c("T-031", man_p, E::AckTimeout(65_536), K::Error, R::InvalidCommandId, NC, Same),
        c("T-032", man_p, E::AckTimeout(4), K::SafeSide, R::ActuatorNoResponse, off(5), Is(st(NO_RESPONSE, None, pend(5, 0), Some(200), 6))),
        c("T-033", man_p, E::AckTimeout(2), K::Ignored, R::StaleAckTimeout, NC, Same),
        c("T-034", man, E::Reset, K::Ignored, R::NotInFault, NC, Same),
        // ---- AUTO
        c("T-035", au, E::ReqOff, K::Accepted, R::Ok, off(5), Is(st(m_off, Some(32), pend(5, 0), Some(200), 6))),
        c("T-036", au, E::ReqManual(101), K::Error, R::InvalidBrightness, NC, Same),
        c("T-037", au, E::ReqManual(0), K::Accepted, R::Ok, off(5), Is(st(manual(0), Some(32), pend(5, 0), Some(200), 6))),
        c("T-038", au, E::ReqAuto, K::Accepted, R::Ok, NC, Same),
        c("T-039", au, E::Sample(100_001), K::Error, R::InvalidSample, NC, Same),
        c("T-040", au, E::Sample(1000), K::Accepted, R::Ok, set(5, 80), Is(st(auto(80), Some(32), pend(5, 80), Some(1000), 6))),
        c("T-041", au, E::InputTimeout, K::SafeSide, R::InputTimeoutSafeOff, off(5), Is(st(m_off, Some(32), pend(5, 0), None, 6))),
        c("T-042", au_p, E::AckOk(0), K::Error, R::InvalidCommandId, NC, Same),
        c("T-043", au_p, E::AckOk(4), K::Accepted, R::AckConfirmed, set(5, 38), Is(st(auto(38), Some(32), pend(5, 38), Some(300), 6))),
        c("T-044", au_p, E::AckOk(5), K::Ignored, R::StaleOrDuplicateAck, NC, Same),
        c("T-045", au_p, E::AckFail(65_536), K::Error, R::InvalidCommandId, NC, Same),
        c("T-046", au_p, E::AckFail(4), K::SafeSide, R::ActuatorFailed, off(5), Is(st(FAILED, None, pend(5, 0), Some(300), 6))),
        c("T-047", au_p, E::AckFail(3), K::Ignored, R::StaleOrDuplicateAck, NC, Same),
        c("T-048", au_p, E::AckTimeout(0), K::Error, R::InvalidCommandId, NC, Same),
        c("T-049", au_p, E::AckTimeout(4), K::SafeSide, R::ActuatorNoResponse, off(5), Is(st(NO_RESPONSE, None, pend(5, 0), Some(300), 6))),
        c("T-050", au_p, E::AckTimeout(1), K::Ignored, R::StaleAckTimeout, NC, Same),
        c("T-051", au, E::Reset, K::Ignored, R::NotInFault, NC, Same),
        // ---- FAULT
        c("T-052", f_unknown, E::ReqOff, K::Accepted, R::FaultOffRequest, off(6), Is(st(FAILED, None, pend(6, 0), Some(200), 7))),
        c("T-053", f_unknown, E::ReqManual(101), K::Error, R::InvalidBrightness, NC, Same),
        c("T-054", f_unknown, E::ReqManual(50), K::Rejected, R::FaultActive, NC, Same),
        c("T-055", f_unknown, E::ReqAuto, K::Rejected, R::FaultActive, NC, Same),
        c("T-056", f_unknown, E::Sample(100_001), K::Error, R::InvalidSample, NC, Same),
        c("T-057", f_unknown, E::Sample(0), K::Accepted, R::Ok, NC, Is(st(FAILED, None, None, Some(0), 6))),
        c("T-058", f_pending, E::InputTimeout, K::SafeSide, R::InputTimeoutSafeOff, NC, Is(st(FAILED, None, pend(5, 0), None, 6))),
        c("T-059", f_pending, E::AckOk(0), K::Error, R::InvalidCommandId, NC, Same),
        c("T-060", f_pending, E::AckOk(5), K::Accepted, R::AckConfirmed, NC, Is(st(FAILED, Some(0), None, Some(200), 6))),
        c("T-061", f_pending, E::AckOk(4), K::Ignored, R::StaleOrDuplicateAck, NC, Same),
        c("T-062", f_pending, E::AckFail(65_536), K::Error, R::InvalidCommandId, NC, Same),
        c("T-063", f_pending, E::AckFail(5), K::SafeSide, R::FaultOffFailed, NC, Is(st(FAILED, None, None, Some(200), 6))),
        c("T-064", f_pending, E::AckFail(4), K::Ignored, R::StaleOrDuplicateAck, NC, Same),
        c("T-065", f_pending, E::AckTimeout(0), K::Error, R::InvalidCommandId, NC, Same),
        c("T-066", f_pending, E::AckTimeout(5), K::SafeSide, R::FaultOffNoResponse, NC, Is(st(FAILED, None, None, Some(200), 6))),
        c("T-067", f_pending, E::AckTimeout(4), K::Ignored, R::StaleAckTimeout, NC, Same),
        c("T-068", f_recovered, E::Reset, K::Accepted, R::ResetAccepted, NC, Is(st(m_off, Some(0), None, None, 6))),
        c("T-069", f_pending, E::Reset, K::Rejected, R::RecoveryConditionNotMet, NC, Same),
    ]
}

/// Row ID -> (decision, reason, requirement IDs) from the transition table.
fn table() -> BTreeMap<String, (String, String, Vec<String>)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/requirements/lighting-transitions.csv"
    );
    let text = std::fs::read_to_string(path).expect("transition table is readable");
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().expect("header").split(',').collect();
    let col = |name: &str| header.iter().position(|h| *h == name).expect(name);
    let (row, decision, reason, reqs) = (
        col("row_id"),
        col("decision"),
        col("reason"),
        col("requirements"),
    );
    lines
        .filter(|l| !l.is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            let req_ids = f[reqs].split(';').map(str::to_string).collect();
            (
                f[row].to_string(),
                (f[decision].to_string(), f[reason].to_string(), req_ids),
            )
        })
        .collect()
}

fn check(case: &Case) {
    let d = decide(&case.before, case.event);
    let row = case.row;
    assert_eq!(d.kind, case.kind, "{row}: decision kind");
    assert_eq!(d.reason, case.reason, "{row}: reason");
    assert_eq!(d.command, case.command, "{row}: command");
    let expected = match &case.after {
        After::Same => case.before,
        After::Is(s) => *s,
    };
    assert_eq!(d.next, expected, "{row}: next state");
}

/// Runs every row that the table links to `requirement` and returns how many.
fn check_requirement(requirement: &str) -> usize {
    let table = table();
    let rows: BTreeSet<&str> = table
        .iter()
        .filter(|(_, (_, _, reqs))| reqs.iter().any(|r| r == requirement))
        .map(|(row, _)| row.as_str())
        .collect();
    assert!(!rows.is_empty(), "no table row refines {requirement}");
    let cases = cases();
    for row in &rows {
        let case = cases
            .iter()
            .find(|c| c.row == *row)
            .expect("a case per row");
        check(case);
    }
    rows.len()
}

#[test]
fn every_table_row_has_exactly_one_case_with_the_table_kind_and_reason() {
    let table = table();
    let cases = cases();
    assert_eq!(
        table.len(),
        69,
        "transition table has 69 rows (lighting.md §6.1)"
    );
    let ids: BTreeSet<&str> = cases.iter().map(|c| c.row).collect();
    assert_eq!(ids.len(), cases.len(), "duplicate row in cases()");
    let table_ids: BTreeSet<&str> = table.keys().map(String::as_str).collect();
    assert_eq!(ids, table_ids, "cases() and the table list different rows");
    for c in &cases {
        let (decision, reason, _) = &table[c.row];
        assert_eq!(
            c.kind.name(),
            decision,
            "{}: kind differs from the table",
            c.row
        );
        assert_eq!(
            c.reason.name(),
            reason,
            "{}: reason differs from the table",
            c.row
        );
        check(c);
    }
}

// One test per requirement ID of lighting.md §8 that the table refines.
// LGT-004.2 (deadlines) is tested in tests/deadline.rs and LGT-006.1 is out
// of scope (C ABI, E16-04).

#[test]
fn lgt_001_1_exactly_one_mode() {
    check_requirement("LGT-001.1");
}

#[test]
fn lgt_001_2_mode_parameters() {
    check_requirement("LGT-001.2");
}

#[test]
fn lgt_002_1_brightness_accepted_only_in_range() {
    check_requirement("LGT-002.1");
}

#[test]
fn lgt_002_2_no_rounding_or_saturation() {
    check_requirement("LGT-002.2");
}

#[test]
fn lgt_002_3_lux_accepted_only_in_range() {
    check_requirement("LGT-002.3");
}

#[test]
fn lgt_002_4_auto_brightness_conversion() {
    check_requirement("LGT-002.4");
}

#[test]
fn lgt_003_1_fault_rejects_lighting_requests() {
    check_requirement("LGT-003.1");
}

#[test]
fn lgt_003_2_fault_left_only_by_valid_reset() {
    check_requirement("LGT-003.2");
}

#[test]
fn lgt_003_3_fault_entered_by_matching_failure_or_timeout() {
    check_requirement("LGT-003.3");
}

#[test]
fn lgt_003_4_fault_issues_commands_only_on_req_off() {
    check_requirement("LGT-003.4");
}

#[test]
fn lgt_004_1_input_timeout_targets_off() {
    check_requirement("LGT-004.1");
}

#[test]
fn lgt_004_3_no_automatic_relighting() {
    check_requirement("LGT-004.3");
}

#[test]
fn lgt_004_4_error_is_not_safe_side() {
    check_requirement("LGT-004.4");
}

#[test]
fn lgt_005_1_confirmed_output_separate_from_mode() {
    check_requirement("LGT-005.1");
}

#[test]
fn lgt_005_2_one_pending_command() {
    check_requirement("LGT-005.2");
}

#[test]
fn lgt_005_3_unmatched_acks_ignored() {
    check_requirement("LGT-005.3");
}

#[test]
fn lgt_005_4_failure_makes_output_unknown() {
    check_requirement("LGT-005.4");
}

#[test]
fn lgt_005_5_command_id_range() {
    check_requirement("LGT-005.5");
}

#[test]
fn lgt_005_6_every_command_is_resolved() {
    check_requirement("LGT-005.6");
}

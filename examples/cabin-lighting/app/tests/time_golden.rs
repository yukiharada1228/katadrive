//! Numeric golden for time: same input, same result as baseline A (E07-03;
//! CORE-05, LGT-004.2, EXP-01).
//!
//! The `input_deadline` and `ack_deadline` lines of
//! `testdata/numeric/c-baseline-a-v1.tsv` record, for an origin and a time
//! `t`, whether the deadline monitor of baseline A (`kd_deadline_tick`)
//! reports a time reversal, no expiry, or an expiry with its due time. The
//! checked time arithmetic of this crate must give the same answer for
//! every line. See `kd-lighting-domain/tests/numeric_golden.rs` for the
//! other lines.

use kd_lighting_app::time::{DurationMs, TimeError, TimestampMs, expired_due};

const GOLDEN: &str = include_str!("../../../../testdata/numeric/c-baseline-a-v1.tsv");

fn parse_u64(s: &str) -> u64 {
    s.parse()
        .unwrap_or_else(|e| panic!("bad number {s:?}: {e}"))
}

fn render(r: Result<Option<TimestampMs>, TimeError>) -> String {
    match r {
        Ok(None) => "ok none".to_owned(),
        Ok(Some(due)) => format!("ok due {}", due.ms()),
        Err(TimeError::Reversed) => "time_reversed".to_owned(),
        Err(TimeError::Overflow) => "overflow".to_owned(),
    }
}

#[test]
fn time_golden_matches_baseline_a() {
    let mut counts = [0usize; 2];
    for line in GOLDEN.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let (deadline, slot) = match f.first() {
            Some(&"input_deadline") => (DurationMs::INPUT_DEADLINE, 0),
            Some(&"ack_deadline") => (DurationMs::ACK_DEADLINE, 1),
            _ => continue,
        };
        let [_, origin, now, expected] = f.as_slice() else {
            panic!("bad golden line: {line}");
        };
        let got = render(expired_due(
            TimestampMs::from_ms(parse_u64(origin)),
            deadline,
            TimestampMs::from_ms(parse_u64(now)),
        ));
        assert_eq!(&got, expected, "{line}");
        counts[slot] += 1;
    }
    // Guard against an empty or truncated file (dump_numeric.c).
    assert_eq!(counts, [15, 10]);
}

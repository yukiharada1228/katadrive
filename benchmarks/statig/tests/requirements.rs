//! Unit tests per requirement (lighting.md §8). Each test name starts with the
//! requirement ID it verifies (`lgt_003_1_...` for LGT-003.1).
//! LGT-002 and the boundary values are in `boundaries.rs`, LGT-004.2 (deadline
//! monitor) in `deadline.rs`, the property tests in `properties.rs`.

mod common;

use common::{assert_unchanged, b, id, lux, off, pending, run, set, state, step};
use lighting_statig::{
    Brightness, Command, Controller, DecisionKind, FaultReason, Input, Mode, Reason, Snapshot,
};

const FAULT: Mode = Mode::Fault(FaultReason::ActuatorFailed);

#[test]
fn lgt_001_1_initial_mode_is_off_and_each_request_selects_one_mode() {
    let c = Controller::new();
    assert_eq!(c.snapshot(), Snapshot::INITIAL);
    let (c, _) = run(
        &Snapshot::INITIAL,
        &[Input::ReqManual { brightness: 40 }, Input::ReqAuto],
    );
    assert_eq!(c.snapshot().mode, Mode::Auto(b(20)));
    let (c, _) = run(&state(Mode::Auto(b(20))), &[Input::ReqOff]);
    assert_eq!(c.snapshot().mode, Mode::Off);
}

#[test]
fn lgt_001_2_manual_auto_fault_carry_their_parameter() {
    let (c, _) = run(&Snapshot::INITIAL, &[Input::ReqManual { brightness: 40 }]);
    assert_eq!(c.snapshot().mode, Mode::Manual(b(40)));
    let (c, _) = run(
        &Snapshot::INITIAL,
        &[Input::Sample { lux: 1000 }, Input::ReqAuto],
    );
    assert_eq!(c.snapshot().mode, Mode::Auto(b(80)));
    let (c, _) = run(
        &Snapshot::INITIAL,
        &[
            Input::ReqManual { brightness: 40 },
            Input::AckTimeout { command_id: 1 },
        ],
    );
    assert_eq!(
        c.snapshot().mode,
        Mode::Fault(FaultReason::ActuatorNoResponse)
    );
}

#[test]
fn lgt_003_1_fault_rejects_normal_requests_without_state_change() {
    let s = Snapshot {
        mode: FAULT,
        confirmed_output: Some(Brightness::OFF),
        ..Snapshot::INITIAL
    };
    for input in [Input::ReqManual { brightness: 50 }, Input::ReqAuto] {
        assert_unchanged(&s, input, DecisionKind::Rejected, Reason::FaultActive);
    }
    // An out-of-range brightness is an ERROR first (T-053).
    assert_unchanged(
        &s,
        Input::ReqManual { brightness: 101 },
        DecisionKind::Error,
        Reason::InvalidBrightness,
    );
}

#[test]
fn lgt_003_2_reset_leaves_fault_only_with_recovery_condition() {
    let recovered = Snapshot {
        mode: FAULT,
        confirmed_output: Some(Brightness::OFF),
        ..Snapshot::INITIAL
    };
    let (d, after) = step(&recovered, Input::Reset);
    assert_eq!(
        (d.kind(), d.reason, d.command),
        (
            DecisionKind::Accepted,
            Reason::ResetAccepted,
            Command::NoChange
        )
    );
    assert_eq!(
        after,
        Snapshot {
            mode: Mode::Off,
            ..recovered
        }
    );

    for (confirmed, pend) in [
        (None, None),
        (Some(b(30)), None),
        (Some(b(0)), pending(3, 0)),
    ] {
        let s = Snapshot {
            mode: FAULT,
            confirmed_output: confirmed,
            pending: pend,
            ..Snapshot::INITIAL
        };
        assert_unchanged(
            &s,
            Input::Reset,
            DecisionKind::Rejected,
            Reason::RecoveryConditionNotMet,
        );
    }
    // RESET outside FAULT is IGNORED (T-017, T-034, T-051).
    for mode in [Mode::Off, Mode::Manual(b(5)), Mode::Auto(b(20))] {
        assert_unchanged(
            &state(mode),
            Input::Reset,
            DecisionKind::Ignored,
            Reason::NotInFault,
        );
    }
}

#[test]
fn lgt_003_3_fault_entered_only_by_matching_failure_and_issues_off() {
    for mode in [Mode::Off, Mode::Manual(b(60)), Mode::Auto(b(50))] {
        let s = Snapshot {
            mode,
            confirmed_output: Some(b(10)),
            pending: pending(9, 60),
            next_command_id: id(10),
            ..Snapshot::INITIAL
        };
        let (d, after) = step(&s, Input::AckFail { command_id: 9 });
        assert_eq!((d.reason, d.command), (Reason::ActuatorFailed, off(10)));
        assert_eq!(after.mode, Mode::Fault(FaultReason::ActuatorFailed));
        let (d, after) = step(&s, Input::AckTimeout { command_id: 9 });
        assert_eq!((d.reason, d.command), (Reason::ActuatorNoResponse, off(10)));
        assert_eq!(after.mode, Mode::Fault(FaultReason::ActuatorNoResponse));
        // INPUT_TIMEOUT and ERRORs never lead to FAULT.
        for input in [Input::InputTimeout, Input::AckFail { command_id: 0 }] {
            assert_ne!(step(&s, input).1.mode, after.mode);
        }
    }
}

#[test]
fn lgt_003_4_in_fault_only_req_off_issues_a_command() {
    let s = Snapshot {
        mode: FAULT,
        confirmed_output: None,
        pending: pending(4, 0),
        last_lux: Some(lux(10)),
        next_command_id: id(5),
    };
    for input in [
        Input::InputTimeout,
        Input::AckOk { command_id: 4 },
        Input::AckFail { command_id: 4 },
        Input::AckTimeout { command_id: 4 },
        Input::Sample { lux: 3 },
        Input::Reset,
    ] {
        assert_eq!(step(&s, input).0.command, Command::NoChange, "{input:?}");
    }
    // FAULT, off failed, then REQ_OFF: the only way to retry (T-052).
    let no_pending = Snapshot { pending: None, ..s };
    let (d, _) = step(&no_pending, Input::ReqOff);
    assert_eq!(
        (d.kind(), d.reason, d.command),
        (DecisionKind::Accepted, Reason::FaultOffRequest, off(5))
    );
}

#[test]
fn lgt_004_1_input_timeout_targets_off_in_every_state() {
    for mode in [Mode::Off, Mode::Manual(b(60)), Mode::Auto(b(50))] {
        let s = Snapshot {
            mode,
            confirmed_output: Some(b(60)),
            last_lux: Some(lux(500)),
            ..Snapshot::INITIAL
        };
        let (d, after) = step(&s, Input::InputTimeout);
        assert_eq!(
            (d.kind(), d.reason, d.command),
            (DecisionKind::SafeSide, Reason::InputTimeoutSafeOff, off(1))
        );
        assert_eq!((after.mode, after.last_lux), (Mode::Off, None));
    }
    let s = Snapshot {
        mode: FAULT,
        last_lux: Some(lux(500)),
        ..Snapshot::INITIAL
    };
    let (d, after) = step(&s, Input::InputTimeout);
    assert_eq!(
        (d.kind(), d.command),
        (DecisionKind::SafeSide, Command::NoChange)
    );
    assert_eq!((after.mode, after.last_lux), (FAULT, None));
}

#[test]
fn lgt_004_3_no_automatic_relight_after_input_recovers() {
    let (c, d) = run(
        &Snapshot::INITIAL,
        &[
            Input::ReqManual { brightness: 50 },
            Input::AckOk { command_id: 1 },
            Input::InputTimeout,
            Input::AckOk { command_id: 2 },
            Input::Sample { lux: 300 },
            Input::Sample { lux: 400 },
        ],
    );
    assert_eq!(d[2].command, off(2));
    assert!(d[4..].iter().all(|d| d.command == Command::NoChange));
    assert_eq!(c.snapshot().mode, Mode::Off);
    assert_eq!(c.snapshot().confirmed_output, Some(Brightness::OFF));
}

#[test]
fn lgt_004_4_error_is_distinct_from_safe_side_and_changes_nothing() {
    let s = Snapshot {
        mode: Mode::Manual(b(30)),
        confirmed_output: Some(b(30)),
        pending: pending(2, 30),
        last_lux: Some(lux(1)),
        next_command_id: id(3),
    };
    for (input, reason) in [
        (
            Input::ReqManual { brightness: 101 },
            Reason::InvalidBrightness,
        ),
        (Input::Sample { lux: 100_001 }, Reason::InvalidSample),
        (Input::AckOk { command_id: 0 }, Reason::InvalidCommandId),
        (
            Input::AckFail { command_id: 65536 },
            Reason::InvalidCommandId,
        ),
        (
            Input::AckTimeout { command_id: 65536 },
            Reason::InvalidCommandId,
        ),
    ] {
        assert_unchanged(&s, input, DecisionKind::Error, reason);
    }
    assert_eq!(
        step(&s, Input::InputTimeout).0.kind(),
        DecisionKind::SafeSide
    );
}

#[test]
fn lgt_005_1_confirmed_output_changes_only_on_matching_success() {
    let (c, d) = run(
        &Snapshot::INITIAL,
        &[
            Input::ReqManual { brightness: 70 },
            Input::ReqManual { brightness: 80 },
        ],
    );
    assert_eq!(d[0].command, set(1, 70));
    assert_eq!(c.snapshot().mode, Mode::Manual(b(80)));
    assert_eq!(
        c.snapshot().confirmed_output,
        None,
        "mode and confirmed output are separate"
    );

    let (c, d) = run(
        &Snapshot::INITIAL,
        &[
            Input::ReqManual { brightness: 70 },
            Input::AckOk { command_id: 1 },
        ],
    );
    assert_eq!(d[1].reason, Reason::AckConfirmed);
    assert_eq!(c.snapshot().confirmed_output, Some(b(70)));
}

#[test]
fn lgt_005_2_one_pending_command_and_follow_after_ack() {
    let (c, d) = run(
        &Snapshot::INITIAL,
        &[
            Input::ReqManual { brightness: 10 },
            Input::ReqManual { brightness: 20 },
            Input::ReqAuto,
            Input::AckOk { command_id: 1 },
            Input::AckOk { command_id: 2 },
        ],
    );
    assert_eq!(d[0].command, set(1, 10));
    assert_eq!(
        d[1].command,
        Command::NoChange,
        "not replaced while pending"
    );
    assert_eq!(d[2].command, Command::NoChange);
    assert_eq!(
        d[3].command,
        set(2, 20),
        "follows AUTO (no sample: 20) after the ack"
    );
    assert_eq!(d[4].command, Command::NoChange);
    assert_eq!(c.snapshot().confirmed_output, Some(b(20)));
}

#[test]
fn lgt_005_3_unmatched_responses_are_ignored() {
    let s = Snapshot {
        mode: Mode::Manual(b(30)),
        pending: pending(5, 30),
        next_command_id: id(6),
        ..Snapshot::INITIAL
    };
    for cid in [1, 4, 6, 65535] {
        assert_unchanged(
            &s,
            Input::AckOk { command_id: cid },
            DecisionKind::Ignored,
            Reason::StaleOrDuplicateAck,
        );
        assert_unchanged(
            &s,
            Input::AckFail { command_id: cid },
            DecisionKind::Ignored,
            Reason::StaleOrDuplicateAck,
        );
        assert_unchanged(
            &s,
            Input::AckTimeout { command_id: cid },
            DecisionKind::Ignored,
            Reason::StaleAckTimeout,
        );
    }
    // Duplicate success after the first one.
    let (_, d) = run(
        &s,
        &[
            Input::AckOk { command_id: 5 },
            Input::AckOk { command_id: 5 },
        ],
    );
    assert_eq!(d[1].reason, Reason::StaleOrDuplicateAck);
}

#[test]
fn lgt_005_4_matching_failure_makes_output_unknown_without_retry() {
    let s = Snapshot {
        mode: FAULT,
        confirmed_output: Some(b(40)),
        pending: pending(8, 0),
        next_command_id: id(9),
        ..Snapshot::INITIAL
    };
    let (d, after) = step(&s, Input::AckFail { command_id: 8 });
    assert_eq!(
        (d.reason, d.command),
        (Reason::FaultOffFailed, Command::NoChange)
    );
    assert_eq!((after.confirmed_output, after.pending), (None, None));
    let (d, after) = step(&s, Input::AckTimeout { command_id: 8 });
    assert_eq!(
        (d.reason, d.command),
        (Reason::FaultOffNoResponse, Command::NoChange)
    );
    assert_eq!((after.confirmed_output, after.pending), (None, None));
}

#[test]
fn lgt_005_5_command_id_zero_and_above_65535_are_errors() {
    for mode in [Mode::Off, Mode::Manual(b(30)), Mode::Auto(b(30)), FAULT] {
        let s = Snapshot {
            mode,
            pending: pending(1, 30),
            ..Snapshot::INITIAL
        };
        for cid in [0, 65536, 65537, u32::MAX] {
            for input in [
                Input::AckOk { command_id: cid },
                Input::AckFail { command_id: cid },
                Input::AckTimeout { command_id: cid },
            ] {
                assert_unchanged(&s, input, DecisionKind::Error, Reason::InvalidCommandId);
            }
        }
    }
}

#[test]
fn lgt_005_6_unanswered_command_leads_to_fault_while_inputs_change() {
    // S10-like: AUTO with samples every 100 ms, the actuator never answers.
    let (c, d) = run(
        &Snapshot::INITIAL,
        &[
            Input::ReqAuto,
            Input::Sample { lux: 100 },
            Input::Sample { lux: 900 },
            Input::AckTimeout { command_id: 1 },
        ],
    );
    assert_eq!(d[0].command, set(1, 20));
    assert!(d[1..3].iter().all(|d| d.command == Command::NoChange));
    assert_eq!(
        (d[3].reason, d[3].command),
        (Reason::ActuatorNoResponse, off(2))
    );
    assert_eq!(
        c.snapshot().mode,
        Mode::Fault(FaultReason::ActuatorNoResponse)
    );
}

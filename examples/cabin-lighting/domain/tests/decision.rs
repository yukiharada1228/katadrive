//! The decision type (Issue E08-02; lighting.md §5.5, ADR-0008 D-1..D-3).

use kd_lighting_domain::{
    AcceptedReason, Command, Decision, DecisionKind, IgnoredReason, InputError, LightingEvent,
    LightingState, Reason, RejectedReason, SafeSideReason, decide,
};

/// The 17 reason codes of lighting.md §5.5 with their decision kinds, in
/// the order of the specification table.
const SPEC: [(&str, &str); 17] = [
    ("OK", "ACCEPTED"),
    ("ACK_CONFIRMED", "ACCEPTED"),
    ("FAULT_OFF_REQUEST", "ACCEPTED"),
    ("RESET_ACCEPTED", "ACCEPTED"),
    ("INPUT_TIMEOUT_SAFE_OFF", "SAFE_SIDE"),
    ("ACTUATOR_FAILED", "SAFE_SIDE"),
    ("ACTUATOR_NO_RESPONSE", "SAFE_SIDE"),
    ("FAULT_OFF_FAILED", "SAFE_SIDE"),
    ("FAULT_OFF_NO_RESPONSE", "SAFE_SIDE"),
    ("FAULT_ACTIVE", "REJECTED"),
    ("RECOVERY_CONDITION_NOT_MET", "REJECTED"),
    ("NOT_IN_FAULT", "IGNORED"),
    ("STALE_OR_DUPLICATE_ACK", "IGNORED"),
    ("STALE_ACK_TIMEOUT", "IGNORED"),
    ("INVALID_BRIGHTNESS", "ERROR"),
    ("INVALID_SAMPLE", "ERROR"),
    ("INVALID_COMMAND_ID", "ERROR"),
];

const ALL: [Reason; 17] = [
    Reason::Accepted(AcceptedReason::Ok),
    Reason::Accepted(AcceptedReason::AckConfirmed),
    Reason::Accepted(AcceptedReason::FaultOffRequest),
    Reason::Accepted(AcceptedReason::ResetAccepted),
    Reason::SafeSide(SafeSideReason::InputTimeoutSafeOff),
    Reason::SafeSide(SafeSideReason::ActuatorFailed),
    Reason::SafeSide(SafeSideReason::ActuatorNoResponse),
    Reason::SafeSide(SafeSideReason::FaultOffFailed),
    Reason::SafeSide(SafeSideReason::FaultOffNoResponse),
    Reason::Rejected(RejectedReason::FaultActive),
    Reason::Rejected(RejectedReason::RecoveryConditionNotMet),
    Reason::Ignored(IgnoredReason::NotInFault),
    Reason::Ignored(IgnoredReason::StaleOrDuplicateAck),
    Reason::Ignored(IgnoredReason::StaleAckTimeout),
    Reason::Error(InputError::InvalidBrightness),
    Reason::Error(InputError::InvalidSample),
    Reason::Error(InputError::InvalidCommandId),
];

/// lighting.md §5.5: names and kinds of all reason codes.
#[test]
fn reason_names_and_kinds_match_the_specification() {
    let actual: Vec<(&str, &str)> = ALL.iter().map(|r| (r.name(), r.kind().name())).collect();
    assert_eq!(actual, SPEC);
}

/// ADR-0008 D-3: the flat view of REJECTED, IGNORED and ERROR is "state
/// unchanged, no command".
#[test]
fn non_changing_kinds_keep_state_and_issue_nothing() {
    let s = decide(
        &LightingState::initial(),
        LightingEvent::ReqManual { brightness: 30 },
    );
    let s = s.next_state(&LightingState::initial());
    for d in [
        Decision::Rejected(RejectedReason::FaultActive),
        Decision::Ignored(IgnoredReason::NotInFault),
        Decision::Error(InputError::InvalidSample),
    ] {
        assert_eq!(d.next_state(&s), s);
        assert_eq!(d.command(), Command::NoChange);
    }
    let kinds: Vec<DecisionKind> = [
        decide(&s, LightingEvent::Reset),
        decide(&s, LightingEvent::Sample { lux: 100_001 }),
        decide(&s, LightingEvent::AckOk { command_id: 1 }),
    ]
    .iter()
    .map(Decision::kind)
    .collect();
    assert_eq!(
        kinds,
        [
            DecisionKind::Ignored,
            DecisionKind::Error,
            DecisionKind::Accepted
        ]
    );
}

/// lighting.md §7.4: the deadline monitor receives the issued command ID.
#[test]
fn issued_command_id_for_the_deadline_monitor() {
    let s = LightingState::initial();
    let d = decide(&s, LightingEvent::ReqManual { brightness: 30 });
    assert_eq!(d.command().id().map(|id| id.get()), Some(1));
    assert_eq!(Command::NoChange.id(), None);
}

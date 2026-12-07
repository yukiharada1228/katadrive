/*
 * Baseline A (Issue E05-02): lighting decision function.
 *
 * Every branch below cites the row of docs/requirements/lighting-transitions.csv
 * it implements. Guards are evaluated in the row priority order of the table.
 */
#include "kd_lighting.h"

/* ---- Checked values ------------------------------------------------------ */

bool kd_brightness_from_raw(uint32_t raw, kd_brightness_t *out) {
    if (raw > KD_BRIGHTNESS_MAX) {
        return false; /* LGT-002.1/.2: reject, never clamp */
    }
    out->percent = (uint8_t)raw;
    return true;
}

bool kd_lux_from_raw(uint32_t raw, kd_lux_t *out) {
    if (raw > KD_LUX_MAX) {
        return false; /* LGT-002.3 */
    }
    out->lux = raw;
    return true;
}

bool kd_command_id_from_raw(uint32_t raw, kd_command_id_t *out) {
    if ((raw < KD_COMMAND_ID_MIN) || (raw > KD_COMMAND_ID_MAX)) {
        return false; /* LGT-005.5: 0 and >= 65536 are errors, no modulo */
    }
    out->value = (uint16_t)raw;
    return true;
}

kd_brightness_t kd_auto_brightness(kd_lux_t lux) {
    /* LGT-002.4: integer arithmetic, truncation; intermediate max 60000. */
    const uint32_t capped = (lux.lux < KD_AUTO_LUX_KNEE) ? lux.lux : KD_AUTO_LUX_KNEE;
    const uint32_t value = KD_AUTO_BRIGHTNESS_MIN + ((KD_AUTO_BRIGHTNESS_SPAN * capped) / KD_AUTO_LUX_KNEE);
    kd_brightness_t result;
    result.percent = (uint8_t)value;
    return result;
}

/* ---- Constructors --------------------------------------------------------- */

kd_mode_t kd_mode_off(void) {
    kd_mode_t m = {0};
    m.tag = KD_MODE_OFF;
    return m;
}

kd_mode_t kd_mode_manual(kd_brightness_t brightness) {
    kd_mode_t m = {0};
    m.tag = KD_MODE_MANUAL;
    m.as.manual = brightness;
    return m;
}

kd_mode_t kd_mode_auto(kd_brightness_t brightness) {
    kd_mode_t m = {0};
    m.tag = KD_MODE_AUTO;
    m.as.automatic = brightness;
    return m;
}

kd_mode_t kd_mode_fault(kd_fault_reason_t reason) {
    kd_mode_t m = {0};
    m.tag = KD_MODE_FAULT;
    m.as.fault = reason;
    return m;
}

kd_state_t kd_state_initial(void) {
    kd_state_t s = {0};
    s.mode = kd_mode_off();
    s.confirmed.known = false;
    s.pending.present = false;
    s.last_lux.received = false;
    s.next_command_id.value = (uint16_t)KD_COMMAND_ID_MIN;
    return s;
}

static bool brightness_ok(kd_brightness_t b) {
    return b.percent <= KD_BRIGHTNESS_MAX;
}

bool kd_state_is_valid(const kd_state_t *state) {
    bool ok = true;
    switch (state->mode.tag) {
    case KD_MODE_OFF:
        break;
    case KD_MODE_MANUAL:
        ok = brightness_ok(state->mode.as.manual);
        break;
    case KD_MODE_AUTO:
        ok = (state->mode.as.automatic.percent >= KD_AUTO_BRIGHTNESS_MIN) &&
             (state->mode.as.automatic.percent <= (KD_AUTO_BRIGHTNESS_MIN + KD_AUTO_BRIGHTNESS_SPAN));
        break;
    case KD_MODE_FAULT:
        ok = (state->mode.as.fault == KD_FAULT_ACTUATOR_FAILED) ||
             (state->mode.as.fault == KD_FAULT_ACTUATOR_NO_RESPONSE);
        break;
    default:
        ok = false; /* tag outside the enumeration */
        break;
    }
    if (state->confirmed.known && !brightness_ok(state->confirmed.value)) {
        ok = false;
    }
    if (state->pending.present && ((state->pending.id.value == 0U) || !brightness_ok(state->pending.brightness))) {
        ok = false;
    }
    if (state->last_lux.received && (state->last_lux.value.lux > KD_LUX_MAX)) {
        ok = false;
    }
    if (state->next_command_id.value == 0U) {
        ok = false;
    }
    return ok;
}

static kd_event_t event_plain(kd_event_tag_t tag) {
    kd_event_t e = {0};
    e.tag = tag;
    return e;
}

static kd_event_t event_with_value(kd_event_tag_t tag, uint32_t raw) {
    kd_event_t e = {0};
    e.tag = tag;
    switch (tag) {
    case KD_EVENT_REQ_MANUAL:
        e.as.brightness_raw = raw;
        break;
    case KD_EVENT_SAMPLE:
        e.as.lux_raw = raw;
        break;
    case KD_EVENT_ACK_OK:
    case KD_EVENT_ACK_FAIL:
    case KD_EVENT_ACK_TIMEOUT:
        e.as.command_id_raw = raw;
        break;
    case KD_EVENT_REQ_OFF:
    case KD_EVENT_REQ_AUTO:
    case KD_EVENT_INPUT_TIMEOUT:
    case KD_EVENT_RESET:
    default:
        break;
    }
    return e;
}

kd_event_t kd_event_req_off(void) {
    return event_plain(KD_EVENT_REQ_OFF);
}
kd_event_t kd_event_req_manual(uint32_t brightness_raw) {
    return event_with_value(KD_EVENT_REQ_MANUAL, brightness_raw);
}
kd_event_t kd_event_req_auto(void) {
    return event_plain(KD_EVENT_REQ_AUTO);
}
kd_event_t kd_event_sample(uint32_t lux_raw) {
    return event_with_value(KD_EVENT_SAMPLE, lux_raw);
}
kd_event_t kd_event_input_timeout(void) {
    return event_plain(KD_EVENT_INPUT_TIMEOUT);
}
kd_event_t kd_event_ack_ok(uint32_t command_id_raw) {
    return event_with_value(KD_EVENT_ACK_OK, command_id_raw);
}
kd_event_t kd_event_ack_fail(uint32_t command_id_raw) {
    return event_with_value(KD_EVENT_ACK_FAIL, command_id_raw);
}
kd_event_t kd_event_ack_timeout(uint32_t command_id_raw) {
    return event_with_value(KD_EVENT_ACK_TIMEOUT, command_id_raw);
}
kd_event_t kd_event_reset(void) {
    return event_plain(KD_EVENT_RESET);
}

/* ---- Decision helpers ----------------------------------------------------- */

static kd_command_t command_none(void) {
    kd_command_t c = {0};
    c.tag = KD_COMMAND_NO_CHANGE;
    return c;
}

/*
 * A decision that leaves the state as it was and issues no command
 * (ERROR, REJECTED, IGNORED; LGT-004.4).
 */
static kd_decision_t unchanged(const kd_state_t *state, kd_decision_kind_t kind, kd_reason_t reason) {
    kd_decision_t d;
    d.kind = kind;
    d.reason = reason;
    d.command = command_none();
    d.next = *state;
    return d;
}

/* Target output of a mode (glossary: OFF and FAULT -> 0). */
static kd_brightness_t target_output(const kd_mode_t *mode) {
    kd_brightness_t t = {0};
    switch (mode->tag) {
    case KD_MODE_MANUAL:
        t = mode->as.manual;
        break;
    case KD_MODE_AUTO:
        t = mode->as.automatic;
        break;
    case KD_MODE_OFF:
    case KD_MODE_FAULT:
    default:
        t.percent = 0U;
        break;
    }
    return t;
}

/*
 * CMD(t), lighting.md section 5.3. Operates on the already updated state
 * *next and may record a new pending command and advance the next ID.
 */
static kd_command_t cmd(kd_state_t *next, kd_brightness_t target) {
    kd_command_t c = command_none();
    if (next->pending.present) {
        return c; /* rule 1: never replace a pending command (LGT-005.2) */
    }
    if (next->confirmed.known && (next->confirmed.value.percent == target.percent)) {
        return c; /* rule 2 */
    }
    /* rule 3 */
    c.tag = (target.percent == 0U) ? KD_COMMAND_OFF : KD_COMMAND_SET;
    c.id = next->next_command_id;
    c.brightness = target;
    next->pending.present = true;
    next->pending.id = c.id;
    next->pending.brightness = target;
    next->next_command_id.value = (next->next_command_id.value == KD_COMMAND_ID_MAX)
                                      ? (uint16_t)KD_COMMAND_ID_MIN
                                      : (uint16_t)(next->next_command_id.value + 1U);
    return c;
}

static kd_brightness_t zero_brightness(void) {
    kd_brightness_t b = {0};
    return b;
}

static bool matches_pending(const kd_state_t *state, kd_command_id_t id) {
    return state->pending.present && (state->pending.id.value == id.value);
}

static kd_decision_t make(kd_decision_kind_t kind, kd_reason_t reason) {
    kd_decision_t d = {0};
    d.kind = kind;
    d.reason = reason;
    d.command = command_none();
    return d;
}

/* ---- Per-event handlers --------------------------------------------------- */

static kd_decision_t on_req_off(const kd_state_t *state) {
    kd_decision_t d;
    if (state->mode.tag == KD_MODE_FAULT) {
        /* T-052: the only FAULT row that may issue a command (LGT-003.4). */
        d = make(KD_DECISION_ACCEPTED, KD_REASON_FAULT_OFF_REQUEST);
        d.next = *state;
    } else {
        /* T-001, T-018, T-035 */
        d = make(KD_DECISION_ACCEPTED, KD_REASON_OK);
        d.next = *state;
        d.next.mode = kd_mode_off();
    }
    d.command = cmd(&d.next, zero_brightness());
    return d;
}

static kd_decision_t on_req_manual(const kd_state_t *state, uint32_t raw) {
    kd_brightness_t b;
    kd_decision_t d;
    if (!kd_brightness_from_raw(raw, &b)) {
        /* T-002, T-019, T-036, T-053 */
        return unchanged(state, KD_DECISION_ERROR, KD_REASON_INVALID_BRIGHTNESS);
    }
    if (state->mode.tag == KD_MODE_FAULT) {
        return unchanged(state, KD_DECISION_REJECTED, KD_REASON_FAULT_ACTIVE); /* T-054 */
    }
    /* T-003, T-020, T-037 */
    d = make(KD_DECISION_ACCEPTED, KD_REASON_OK);
    d.next = *state;
    d.next.mode = kd_mode_manual(b);
    d.command = cmd(&d.next, b);
    return d;
}

static kd_brightness_t auto_from_last(const kd_last_lux_t *last) {
    kd_lux_t lux = {0}; /* not received -> treated as 0 lx -> 20 % */
    if (last->received) {
        lux = last->value;
    }
    return kd_auto_brightness(lux);
}

static kd_decision_t on_req_auto(const kd_state_t *state) {
    kd_decision_t d;
    kd_brightness_t a;
    if (state->mode.tag == KD_MODE_FAULT) {
        return unchanged(state, KD_DECISION_REJECTED, KD_REASON_FAULT_ACTIVE); /* T-055 */
    }
    /* T-004, T-021, T-038 */
    a = auto_from_last(&state->last_lux);
    d = make(KD_DECISION_ACCEPTED, KD_REASON_OK);
    d.next = *state;
    d.next.mode = kd_mode_auto(a);
    d.command = cmd(&d.next, a);
    return d;
}

static kd_decision_t on_sample(const kd_state_t *state, uint32_t raw) {
    kd_lux_t lux;
    kd_decision_t d;
    if (!kd_lux_from_raw(raw, &lux)) {
        /* T-005, T-022, T-039, T-056 */
        return unchanged(state, KD_DECISION_ERROR, KD_REASON_INVALID_SAMPLE);
    }
    d = make(KD_DECISION_ACCEPTED, KD_REASON_OK);
    d.next = *state;
    d.next.last_lux.received = true;
    d.next.last_lux.value = lux;
    if (state->mode.tag == KD_MODE_AUTO) {
        /* T-040 */
        const kd_brightness_t a = kd_auto_brightness(lux);
        d.next.mode = kd_mode_auto(a);
        d.command = cmd(&d.next, a);
    }
    /* T-006, T-023, T-057: NO_CHANGE */
    return d;
}

static kd_decision_t on_input_timeout(const kd_state_t *state) {
    kd_decision_t d = make(KD_DECISION_SAFE_SIDE, KD_REASON_INPUT_TIMEOUT_SAFE_OFF);
    d.next = *state;
    d.next.last_lux.received = false;
    d.next.last_lux.value.lux = 0U;
    if (state->mode.tag != KD_MODE_FAULT) {
        /* T-007, T-024, T-041 */
        d.next.mode = kd_mode_off();
        d.command = cmd(&d.next, zero_brightness());
    }
    /* T-058: FAULT keeps its mode and issues nothing (LGT-003.4) */
    return d;
}

static kd_decision_t on_ack_ok(const kd_state_t *state, uint32_t raw) {
    kd_command_id_t id;
    kd_decision_t d;
    if (!kd_command_id_from_raw(raw, &id)) {
        /* T-008, T-025, T-042, T-059 */
        return unchanged(state, KD_DECISION_ERROR, KD_REASON_INVALID_COMMAND_ID);
    }
    if (!matches_pending(state, id)) {
        /* T-010, T-027, T-044, T-061 */
        return unchanged(state, KD_DECISION_IGNORED, KD_REASON_STALE_OR_DUPLICATE_ACK);
    }
    d = make(KD_DECISION_ACCEPTED, KD_REASON_ACK_CONFIRMED);
    d.next = *state;
    d.next.confirmed.known = true; /* LGT-005.1: only a matching ACK_OK sets it */
    d.next.confirmed.value = state->pending.brightness;
    d.next.pending.present = false;
    if (state->mode.tag != KD_MODE_FAULT) {
        /* T-009, T-026, T-043: follow the latest requested mode */
        const kd_brightness_t t = target_output(&d.next.mode);
        d.command = cmd(&d.next, t);
    }
    /* T-060: no command in FAULT */
    return d;
}

/* Shared body of ACK_FAIL and ACK_TIMEOUT (they differ only in the codes). */
static kd_decision_t on_ack_negative(const kd_state_t *state, uint32_t raw, kd_reason_t stale_reason,
                                     kd_reason_t fault_entry_reason, kd_fault_reason_t fault_reason,
                                     kd_reason_t in_fault_reason) {
    kd_command_id_t id;
    kd_decision_t d;
    if (!kd_command_id_from_raw(raw, &id)) {
        /* T-011, T-014, T-028, T-031, T-045, T-048, T-062, T-065 */
        return unchanged(state, KD_DECISION_ERROR, KD_REASON_INVALID_COMMAND_ID);
    }
    if (!matches_pending(state, id)) {
        /* T-013, T-016, T-030, T-033, T-047, T-050, T-064, T-067 */
        return unchanged(state, KD_DECISION_IGNORED, stale_reason);
    }
    if (state->mode.tag == KD_MODE_FAULT) {
        /* T-063, T-066: no automatic retry (LGT-003.4) */
        d = make(KD_DECISION_SAFE_SIDE, in_fault_reason);
        d.next = *state;
    } else {
        /* T-012, T-015, T-029, T-032, T-046, T-049 (LGT-003.3) */
        d = make(KD_DECISION_SAFE_SIDE, fault_entry_reason);
        d.next = *state;
        d.next.mode = kd_mode_fault(fault_reason);
    }
    d.next.confirmed.known = false; /* LGT-005.4 */
    d.next.confirmed.value.percent = 0U;
    d.next.pending.present = false;
    if (state->mode.tag != KD_MODE_FAULT) {
        d.command = cmd(&d.next, zero_brightness()); /* always OFF: pending cleared */
    }
    return d;
}

static kd_decision_t on_reset(const kd_state_t *state) {
    if (state->mode.tag != KD_MODE_FAULT) {
        /* T-017, T-034, T-051 */
        return unchanged(state, KD_DECISION_IGNORED, KD_REASON_NOT_IN_FAULT);
    }
    if (!state->pending.present && state->confirmed.known && (state->confirmed.value.percent == 0U)) {
        /* T-068: recovery condition (LGT-003.2) */
        kd_decision_t d = make(KD_DECISION_ACCEPTED, KD_REASON_RESET_ACCEPTED);
        d.next = *state;
        d.next.mode = kd_mode_off();
        return d;
    }
    return unchanged(state, KD_DECISION_REJECTED, KD_REASON_RECOVERY_CONDITION_NOT_MET); /* T-069 */
}

kd_decision_t kd_lighting_decide(const kd_state_t *state, const kd_event_t *event) {
    switch (event->tag) {
    case KD_EVENT_REQ_OFF:
        return on_req_off(state);
    case KD_EVENT_REQ_MANUAL:
        return on_req_manual(state, event->as.brightness_raw);
    case KD_EVENT_REQ_AUTO:
        return on_req_auto(state);
    case KD_EVENT_SAMPLE:
        return on_sample(state, event->as.lux_raw);
    case KD_EVENT_INPUT_TIMEOUT:
        return on_input_timeout(state);
    case KD_EVENT_ACK_OK:
        return on_ack_ok(state, event->as.command_id_raw);
    case KD_EVENT_ACK_FAIL:
        return on_ack_negative(state, event->as.command_id_raw, KD_REASON_STALE_OR_DUPLICATE_ACK,
                               KD_REASON_ACTUATOR_FAILED, KD_FAULT_ACTUATOR_FAILED, KD_REASON_FAULT_OFF_FAILED);
    case KD_EVENT_ACK_TIMEOUT:
        return on_ack_negative(state, event->as.command_id_raw, KD_REASON_STALE_ACK_TIMEOUT,
                               KD_REASON_ACTUATOR_NO_RESPONSE, KD_FAULT_ACTUATOR_NO_RESPONSE,
                               KD_REASON_FAULT_OFF_NO_RESPONSE);
    case KD_EVENT_RESET:
        return on_reset(state);
    default:
        break;
    }
    /* Tag outside kd_event_tag_t: see KD_REASON_INVALID_EVENT_TAG. */
    return unchanged(state, KD_DECISION_ERROR, KD_REASON_INVALID_EVENT_TAG);
}

/* ---- Names ---------------------------------------------------------------- */

const char *kd_decision_kind_name(kd_decision_kind_t kind) {
    switch (kind) {
    case KD_DECISION_ACCEPTED:
        return "ACCEPTED";
    case KD_DECISION_SAFE_SIDE:
        return "SAFE_SIDE";
    case KD_DECISION_REJECTED:
        return "REJECTED";
    case KD_DECISION_IGNORED:
        return "IGNORED";
    case KD_DECISION_ERROR:
        return "ERROR";
    default:
        return "?";
    }
}

const char *kd_reason_name(kd_reason_t reason) {
    switch (reason) {
    case KD_REASON_OK:
        return "OK";
    case KD_REASON_ACK_CONFIRMED:
        return "ACK_CONFIRMED";
    case KD_REASON_FAULT_OFF_REQUEST:
        return "FAULT_OFF_REQUEST";
    case KD_REASON_RESET_ACCEPTED:
        return "RESET_ACCEPTED";
    case KD_REASON_INPUT_TIMEOUT_SAFE_OFF:
        return "INPUT_TIMEOUT_SAFE_OFF";
    case KD_REASON_ACTUATOR_FAILED:
        return "ACTUATOR_FAILED";
    case KD_REASON_ACTUATOR_NO_RESPONSE:
        return "ACTUATOR_NO_RESPONSE";
    case KD_REASON_FAULT_OFF_FAILED:
        return "FAULT_OFF_FAILED";
    case KD_REASON_FAULT_OFF_NO_RESPONSE:
        return "FAULT_OFF_NO_RESPONSE";
    case KD_REASON_FAULT_ACTIVE:
        return "FAULT_ACTIVE";
    case KD_REASON_RECOVERY_CONDITION_NOT_MET:
        return "RECOVERY_CONDITION_NOT_MET";
    case KD_REASON_NOT_IN_FAULT:
        return "NOT_IN_FAULT";
    case KD_REASON_STALE_OR_DUPLICATE_ACK:
        return "STALE_OR_DUPLICATE_ACK";
    case KD_REASON_STALE_ACK_TIMEOUT:
        return "STALE_ACK_TIMEOUT";
    case KD_REASON_INVALID_BRIGHTNESS:
        return "INVALID_BRIGHTNESS";
    case KD_REASON_INVALID_SAMPLE:
        return "INVALID_SAMPLE";
    case KD_REASON_INVALID_COMMAND_ID:
        return "INVALID_COMMAND_ID";
    case KD_REASON_INVALID_EVENT_TAG:
        return "INVALID_EVENT_TAG";
    default:
        return "?";
    }
}

const char *kd_mode_tag_name(kd_mode_tag_t tag) {
    switch (tag) {
    case KD_MODE_OFF:
        return "OFF";
    case KD_MODE_MANUAL:
        return "MANUAL";
    case KD_MODE_AUTO:
        return "AUTO";
    case KD_MODE_FAULT:
        return "FAULT";
    default:
        return "?";
    }
}

const char *kd_fault_reason_name(kd_fault_reason_t reason) {
    switch (reason) {
    case KD_FAULT_ACTUATOR_FAILED:
        return "ACTUATOR_FAILED";
    case KD_FAULT_ACTUATOR_NO_RESPONSE:
        return "ACTUATOR_NO_RESPONSE";
    default:
        return "?";
    }
}

const char *kd_command_tag_name(kd_command_tag_t tag) {
    switch (tag) {
    case KD_COMMAND_NO_CHANGE:
        return "NO_CHANGE";
    case KD_COMMAND_SET:
        return "SET";
    case KD_COMMAND_OFF:
        return "OFF";
    default:
        return "?";
    }
}

const char *kd_event_tag_name(kd_event_tag_t tag) {
    switch (tag) {
    case KD_EVENT_REQ_OFF:
        return "REQ_OFF";
    case KD_EVENT_REQ_MANUAL:
        return "REQ_MANUAL";
    case KD_EVENT_REQ_AUTO:
        return "REQ_AUTO";
    case KD_EVENT_SAMPLE:
        return "SAMPLE";
    case KD_EVENT_INPUT_TIMEOUT:
        return "INPUT_TIMEOUT";
    case KD_EVENT_ACK_OK:
        return "ACK_OK";
    case KD_EVENT_ACK_FAIL:
        return "ACK_FAIL";
    case KD_EVENT_ACK_TIMEOUT:
        return "ACK_TIMEOUT";
    case KD_EVENT_RESET:
        return "RESET";
    default:
        return "?";
    }
}

/*
 * Baseline A (Issue E05-02): unit, boundary and property tests.
 *
 * Tiers follow the E24-01 classification (unit / boundary / property /
 * compile-fail); compile-fail tests live in tests/compile_fail/ and the
 * golden scenarios run through kd-harness (Makefile targets). Each test names
 * the requirement IDs of docs/requirements/lighting.md section 8 it checks.
 *
 * Expected values below were derived by hand from the transition table
 * (docs/requirements/lighting-transitions.csv), not from the implementation.
 *
 * Property tests use a fixed-seed xorshift generator. The seed can be changed
 * with the environment variable KD_PROP_SEED (decimal); a failing case prints
 * the seed, the sequence and the step so that it can be replayed.
 */
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "kd_deadline.h"
#include "kd_lighting.h"
#include "kd_test.h"

#define NONE (-1)

/* ---- Builders ---------------------------------------------------------------- */

static kd_brightness_t br(uint32_t percent) {
    kd_brightness_t b = {0};
    b.percent = (uint8_t)percent;
    return b;
}

static kd_mode_t m_off(void) {
    return kd_mode_off();
}
static kd_mode_t m_man(uint32_t b) {
    return kd_mode_manual(br(b));
}
static kd_mode_t m_auto(uint32_t b) {
    return kd_mode_auto(br(b));
}
static kd_mode_t m_fault_f(void) {
    return kd_mode_fault(KD_FAULT_ACTUATOR_FAILED);
}
static kd_mode_t m_fault_n(void) {
    return kd_mode_fault(KD_FAULT_ACTUATOR_NO_RESPONSE);
}

/* State from plain numbers; NONE means unknown / no pending / not received. */
static kd_state_t st(kd_mode_t mode, int32_t confirmed, int32_t pending_id, int32_t pending_b, int32_t lux,
                     int32_t next_id) {
    kd_state_t s = kd_state_initial();
    s.mode = mode;
    if (confirmed != NONE) {
        s.confirmed.known = true;
        s.confirmed.value = br((uint32_t)confirmed);
    }
    if (pending_id != NONE) {
        s.pending.present = true;
        s.pending.id.value = (uint16_t)pending_id;
        s.pending.brightness = br((uint32_t)pending_b);
    }
    if (lux != NONE) {
        s.last_lux.received = true;
        s.last_lux.value.lux = (uint32_t)lux;
    }
    s.next_command_id.value = (uint16_t)next_id;
    return s;
}

static bool mode_eq(const kd_mode_t *a, const kd_mode_t *b) {
    if (a->tag != b->tag) {
        return false;
    }
    switch (a->tag) {
    case KD_MODE_MANUAL:
        return a->as.manual.percent == b->as.manual.percent;
    case KD_MODE_AUTO:
        return a->as.automatic.percent == b->as.automatic.percent;
    case KD_MODE_FAULT:
        return a->as.fault == b->as.fault;
    case KD_MODE_OFF:
    default:
        return true;
    }
}

/* Semantic equality: payloads of absent optionals are not compared. */
static bool state_eq(const kd_state_t *a, const kd_state_t *b) {
    if (!mode_eq(&a->mode, &b->mode) || (a->confirmed.known != b->confirmed.known) ||
        (a->pending.present != b->pending.present) || (a->last_lux.received != b->last_lux.received) ||
        (a->next_command_id.value != b->next_command_id.value)) {
        return false;
    }
    if (a->confirmed.known && (a->confirmed.value.percent != b->confirmed.value.percent)) {
        return false;
    }
    if (a->pending.present && ((a->pending.id.value != b->pending.id.value) ||
                               (a->pending.brightness.percent != b->pending.brightness.percent))) {
        return false;
    }
    if (a->last_lux.received && (a->last_lux.value.lux != b->last_lux.value.lux)) {
        return false;
    }
    return true;
}

static bool command_eq(const kd_command_t *a, const kd_command_t *b) {
    if (a->tag != b->tag) {
        return false;
    }
    switch (a->tag) {
    case KD_COMMAND_SET:
        return (a->id.value == b->id.value) && (a->brightness.percent == b->brightness.percent);
    case KD_COMMAND_OFF:
        return a->id.value == b->id.value;
    case KD_COMMAND_NO_CHANGE:
    default:
        return true;
    }
}

static bool decision_eq(const kd_decision_t *a, const kd_decision_t *b) {
    return (a->kind == b->kind) && (a->reason == b->reason) && command_eq(&a->command, &b->command) &&
           state_eq(&a->next, &b->next);
}

static kd_command_t c_none(void) {
    kd_command_t c = {0};
    c.tag = KD_COMMAND_NO_CHANGE;
    return c;
}

static kd_command_t c_set(uint32_t id, uint32_t b) {
    kd_command_t c = {0};
    c.tag = KD_COMMAND_SET;
    c.id.value = (uint16_t)id;
    c.brightness = br(b);
    return c;
}

static kd_command_t c_off(uint32_t id) {
    kd_command_t c = {0};
    c.tag = KD_COMMAND_OFF;
    c.id.value = (uint16_t)id;
    return c;
}

/* ---- Unit: every row of the transition table ------------------------------- */

typedef struct {
    const char *row;
    const char *requirements;
    kd_state_t before;
    kd_event_t event;
    kd_decision_kind_t kind;
    kd_reason_t reason;
    kd_command_t command;
    kd_state_t after; /* for ERROR / REJECTED / IGNORED this equals before */
} row_case_t;

#define ROW(id, req, before, ev, kind, reason, cmd, after)                                                             \
    {id, req, before, ev, KD_DECISION_##kind, KD_REASON_##reason, cmd, after}
#define SAME(before, ev, id, req, kind, reason) ROW(id, req, before, ev, kind, reason, c_none(), before)

static void test_transition_rows(kd_test_ctx_t *t) {
    /* Base states used by several rows. */
    const kd_state_t off_c0 = st(m_off(), 0, NONE, 0, NONE, 5);
    const kd_state_t off_pend = st(m_off(), NONE, 5, 0, NONE, 6);
    const kd_state_t man = st(m_man(40), 40, NONE, 0, 300, 5);
    const kd_state_t man_pend = st(m_man(40), NONE, 5, 40, 300, 6);
    const kd_state_t aut = st(m_auto(38), 38, NONE, 0, 300, 5);
    const kd_state_t aut_pend = st(m_auto(38), NONE, 5, 38, 300, 6);
    const kd_state_t flt = st(m_fault_f(), NONE, NONE, 0, 300, 7);
    const kd_state_t flt_pend = st(m_fault_n(), NONE, 6, 0, 300, 7);

    const row_case_t rows[] = {
        /* OFF */
        ROW("T-001", "LGT-001.1", st(m_off(), NONE, NONE, 0, NONE, 5), kd_event_req_off(), ACCEPTED, OK, c_off(5),
            st(m_off(), NONE, 5, 0, NONE, 6)),
        SAME(off_c0, kd_event_req_manual(101), "T-002", "LGT-002.1", ERROR, INVALID_BRIGHTNESS),
        ROW("T-003", "LGT-001.2,LGT-002.1", off_c0, kd_event_req_manual(40), ACCEPTED, OK, c_set(5, 40),
            st(m_man(40), 0, 5, 40, NONE, 6)),
        ROW("T-004", "LGT-001.2,LGT-002.4", st(m_off(), 0, NONE, 0, 500, 5), kd_event_req_auto(), ACCEPTED, OK,
            c_set(5, 50), st(m_auto(50), 0, 5, 50, 500, 6)),
        SAME(off_c0, kd_event_sample(100001), "T-005", "LGT-002.3", ERROR, INVALID_SAMPLE),
        ROW("T-006", "LGT-002.3", off_c0, kd_event_sample(300), ACCEPTED, OK, c_none(),
            st(m_off(), 0, NONE, 0, 300, 5)),
        ROW("T-007", "LGT-004.1", st(m_off(), 0, NONE, 0, 300, 5), kd_event_input_timeout(), SAFE_SIDE,
            INPUT_TIMEOUT_SAFE_OFF, c_none(), st(m_off(), 0, NONE, 0, NONE, 5)),
        SAME(off_pend, kd_event_ack_ok(0), "T-008", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-009", "LGT-005.1,LGT-005.2", off_pend, kd_event_ack_ok(5), ACCEPTED, ACK_CONFIRMED, c_none(),
            st(m_off(), 0, NONE, 0, NONE, 6)),
        SAME(off_pend, kd_event_ack_ok(4), "T-010", "LGT-005.3", IGNORED, STALE_OR_DUPLICATE_ACK),
        SAME(off_pend, kd_event_ack_fail(65536), "T-011", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-012", "LGT-003.3,LGT-005.4", off_pend, kd_event_ack_fail(5), SAFE_SIDE, ACTUATOR_FAILED, c_off(6),
            st(m_fault_f(), NONE, 6, 0, NONE, 7)),
        SAME(off_pend, kd_event_ack_fail(4), "T-013", "LGT-005.3", IGNORED, STALE_OR_DUPLICATE_ACK),
        SAME(off_pend, kd_event_ack_timeout(0), "T-014", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-015", "LGT-003.3,LGT-005.4,LGT-005.6", off_pend, kd_event_ack_timeout(5), SAFE_SIDE,
            ACTUATOR_NO_RESPONSE, c_off(6), st(m_fault_n(), NONE, 6, 0, NONE, 7)),
        SAME(off_pend, kd_event_ack_timeout(4), "T-016", "LGT-005.3", IGNORED, STALE_ACK_TIMEOUT),
        SAME(off_c0, kd_event_reset(), "T-017", "LGT-003.2", IGNORED, NOT_IN_FAULT),
        /* MANUAL */
        ROW("T-018", "LGT-001.1", man, kd_event_req_off(), ACCEPTED, OK, c_off(5), st(m_off(), 40, 5, 0, 300, 6)),
        SAME(man, kd_event_req_manual(255), "T-019", "LGT-002.1,LGT-002.2", ERROR, INVALID_BRIGHTNESS),
        ROW("T-020", "LGT-001.2,LGT-002.1", man, kd_event_req_manual(70), ACCEPTED, OK, c_set(5, 70),
            st(m_man(70), 40, 5, 70, 300, 6)),
        ROW("T-021", "LGT-001.2,LGT-002.4", man, kd_event_req_auto(), ACCEPTED, OK, c_set(5, 38),
            st(m_auto(38), 40, 5, 38, 300, 6)),
        SAME(man, kd_event_sample(100001), "T-022", "LGT-002.3", ERROR, INVALID_SAMPLE),
        ROW("T-023", "LGT-002.3", man, kd_event_sample(900), ACCEPTED, OK, c_none(),
            st(m_man(40), 40, NONE, 0, 900, 5)),
        ROW("T-024", "LGT-004.1,LGT-005.2", man_pend, kd_event_input_timeout(), SAFE_SIDE, INPUT_TIMEOUT_SAFE_OFF,
            c_none(), st(m_off(), NONE, 5, 40, NONE, 6)),
        SAME(man_pend, kd_event_ack_ok(65536), "T-025", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-026", "LGT-005.1,LGT-005.2", st(m_man(70), NONE, 5, 40, 300, 6), kd_event_ack_ok(5), ACCEPTED,
            ACK_CONFIRMED, c_set(6, 70), st(m_man(70), 40, 6, 70, 300, 7)),
        SAME(man_pend, kd_event_ack_ok(4), "T-027", "LGT-005.3", IGNORED, STALE_OR_DUPLICATE_ACK),
        SAME(man_pend, kd_event_ack_fail(0), "T-028", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-029", "LGT-003.3,LGT-005.4", man_pend, kd_event_ack_fail(5), SAFE_SIDE, ACTUATOR_FAILED, c_off(6),
            st(m_fault_f(), NONE, 6, 0, 300, 7)),
        SAME(man_pend, kd_event_ack_fail(6), "T-030", "LGT-005.3", IGNORED, STALE_OR_DUPLICATE_ACK),
        SAME(man_pend, kd_event_ack_timeout(70000), "T-031", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-032", "LGT-003.3,LGT-005.4,LGT-005.6", man_pend, kd_event_ack_timeout(5), SAFE_SIDE,
            ACTUATOR_NO_RESPONSE, c_off(6), st(m_fault_n(), NONE, 6, 0, 300, 7)),
        SAME(man_pend, kd_event_ack_timeout(6), "T-033", "LGT-005.3", IGNORED, STALE_ACK_TIMEOUT),
        SAME(man, kd_event_reset(), "T-034", "LGT-003.2", IGNORED, NOT_IN_FAULT),
        /* AUTO */
        ROW("T-035", "LGT-001.1", aut, kd_event_req_off(), ACCEPTED, OK, c_off(5), st(m_off(), 38, 5, 0, 300, 6)),
        SAME(aut, kd_event_req_manual(101), "T-036", "LGT-002.1", ERROR, INVALID_BRIGHTNESS),
        ROW("T-037", "LGT-001.2,LGT-002.1", aut, kd_event_req_manual(0), ACCEPTED, OK, c_off(5),
            st(m_man(0), 38, 5, 0, 300, 6)),
        ROW("T-038", "LGT-001.2,LGT-002.4", aut, kd_event_req_auto(), ACCEPTED, OK, c_none(), aut),
        SAME(aut, kd_event_sample(UINT32_MAX), "T-039", "LGT-002.3", ERROR, INVALID_SAMPLE),
        ROW("T-040", "LGT-002.3,LGT-002.4", aut, kd_event_sample(1000), ACCEPTED, OK, c_set(5, 80),
            st(m_auto(80), 38, 5, 80, 1000, 6)),
        ROW("T-041", "LGT-004.1", aut, kd_event_input_timeout(), SAFE_SIDE, INPUT_TIMEOUT_SAFE_OFF, c_off(5),
            st(m_off(), 38, 5, 0, NONE, 6)),
        SAME(aut_pend, kd_event_ack_ok(0), "T-042", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-043", "LGT-005.1,LGT-005.2", aut_pend, kd_event_ack_ok(5), ACCEPTED, ACK_CONFIRMED, c_none(),
            st(m_auto(38), 38, NONE, 0, 300, 6)),
        SAME(aut_pend, kd_event_ack_ok(4), "T-044", "LGT-005.3", IGNORED, STALE_OR_DUPLICATE_ACK),
        SAME(aut_pend, kd_event_ack_fail(0), "T-045", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-046", "LGT-003.3,LGT-005.4", aut_pend, kd_event_ack_fail(5), SAFE_SIDE, ACTUATOR_FAILED, c_off(6),
            st(m_fault_f(), NONE, 6, 0, 300, 7)),
        SAME(aut_pend, kd_event_ack_fail(4), "T-047", "LGT-005.3", IGNORED, STALE_OR_DUPLICATE_ACK),
        SAME(aut_pend, kd_event_ack_timeout(65536), "T-048", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-049", "LGT-003.3,LGT-005.4,LGT-005.6", aut_pend, kd_event_ack_timeout(5), SAFE_SIDE,
            ACTUATOR_NO_RESPONSE, c_off(6), st(m_fault_n(), NONE, 6, 0, 300, 7)),
        SAME(aut_pend, kd_event_ack_timeout(4), "T-050", "LGT-005.3", IGNORED, STALE_ACK_TIMEOUT),
        SAME(aut, kd_event_reset(), "T-051", "LGT-003.2", IGNORED, NOT_IN_FAULT),
        /* FAULT */
        ROW("T-052", "LGT-003.2,LGT-003.4", flt, kd_event_req_off(), ACCEPTED, FAULT_OFF_REQUEST, c_off(7),
            st(m_fault_f(), NONE, 7, 0, 300, 8)),
        SAME(flt, kd_event_req_manual(101), "T-053", "LGT-002.1", ERROR, INVALID_BRIGHTNESS),
        SAME(flt, kd_event_req_manual(50), "T-054", "LGT-003.1", REJECTED, FAULT_ACTIVE),
        SAME(flt, kd_event_req_auto(), "T-055", "LGT-003.1", REJECTED, FAULT_ACTIVE),
        SAME(flt, kd_event_sample(100001), "T-056", "LGT-002.3", ERROR, INVALID_SAMPLE),
        ROW("T-057", "LGT-002.3", flt, kd_event_sample(0), ACCEPTED, OK, c_none(),
            st(m_fault_f(), NONE, NONE, 0, 0, 7)),
        ROW("T-058", "LGT-004.1,LGT-003.4", flt, kd_event_input_timeout(), SAFE_SIDE, INPUT_TIMEOUT_SAFE_OFF, c_none(),
            st(m_fault_f(), NONE, NONE, 0, NONE, 7)),
        SAME(flt_pend, kd_event_ack_ok(0), "T-059", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-060", "LGT-005.1,LGT-003.4", flt_pend, kd_event_ack_ok(6), ACCEPTED, ACK_CONFIRMED, c_none(),
            st(m_fault_n(), 0, NONE, 0, 300, 7)),
        SAME(flt_pend, kd_event_ack_ok(5), "T-061", "LGT-005.3", IGNORED, STALE_OR_DUPLICATE_ACK),
        SAME(flt_pend, kd_event_ack_fail(65536), "T-062", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-063", "LGT-005.4,LGT-003.4", flt_pend, kd_event_ack_fail(6), SAFE_SIDE, FAULT_OFF_FAILED, c_none(),
            st(m_fault_n(), NONE, NONE, 0, 300, 7)),
        SAME(flt_pend, kd_event_ack_fail(5), "T-064", "LGT-005.3", IGNORED, STALE_OR_DUPLICATE_ACK),
        SAME(flt_pend, kd_event_ack_timeout(0), "T-065", "LGT-005.5", ERROR, INVALID_COMMAND_ID),
        ROW("T-066", "LGT-005.4,LGT-003.4", flt_pend, kd_event_ack_timeout(6), SAFE_SIDE, FAULT_OFF_NO_RESPONSE,
            c_none(), st(m_fault_n(), NONE, NONE, 0, 300, 7)),
        SAME(flt_pend, kd_event_ack_timeout(5), "T-067", "LGT-005.3", IGNORED, STALE_ACK_TIMEOUT),
        ROW("T-068", "LGT-003.2", st(m_fault_f(), 0, NONE, 0, 300, 7), kd_event_reset(), ACCEPTED, RESET_ACCEPTED,
            c_none(), st(m_off(), 0, NONE, 0, 300, 7)),
        SAME(flt, kd_event_reset(), "T-069", "LGT-003.2", REJECTED, RECOVERY_CONDITION_NOT_MET),
    };
    const uint32_t n = (uint32_t)(sizeof rows / sizeof rows[0]);

    KD_CHECK_MSG(t, n == 69U, "expected 69 rows, got %" PRIu32, n);
    for (uint32_t i = 0U; i < n; ++i) {
        const row_case_t *c = &rows[i];
        char expected_id[8];
        kd_decision_t d;
        (void)snprintf(expected_id, sizeof expected_id, "T-%03" PRIu32, i + 1U);
        KD_CHECK_MSG(t, strcmp(c->row, expected_id) == 0, "row order: %s at index of %s", c->row, expected_id);
        KD_CHECK_MSG(t, kd_state_is_valid(&c->before), "%s: precondition state invalid", c->row);
        d = kd_lighting_decide(&c->before, &c->event);
        KD_CHECK_MSG(t, d.kind == c->kind, "%s (%s): kind %s, expected %s", c->row, c->requirements,
                     kd_decision_kind_name(d.kind), kd_decision_kind_name(c->kind));
        KD_CHECK_MSG(t, d.reason == c->reason, "%s (%s): reason %s, expected %s", c->row, c->requirements,
                     kd_reason_name(d.reason), kd_reason_name(c->reason));
        KD_CHECK_MSG(t, command_eq(&d.command, &c->command), "%s (%s): command %s, expected %s", c->row,
                     c->requirements, kd_command_tag_name(d.command.tag), kd_command_tag_name(c->command.tag));
        KD_CHECK_MSG(t, state_eq(&d.next, &c->after), "%s (%s): next state differs", c->row, c->requirements);
        KD_CHECK_MSG(t, kd_state_is_valid(&d.next), "%s: next state invalid", c->row);
    }
}

/* ---- Unit: representation (LGT-001) ------------------------------------------ */

static void test_mode_tagged_union(kd_test_ctx_t *t) {
    kd_state_t s = kd_state_initial();
    KD_CHECK(t, s.mode.tag == KD_MODE_OFF);
    KD_CHECK(t, !s.confirmed.known && !s.pending.present && !s.last_lux.received);
    KD_CHECK(t, s.next_command_id.value == 1U);
    KD_CHECK(t, kd_state_is_valid(&s));
    /* Out-of-enumeration tags and payloads are detected (LGT-001.1/.2). */
    s.mode.tag = (kd_mode_tag_t)7; /* NOLINT(clang-analyzer-optin.core.EnumCastOutOfRange): deliberate invalid tag */
    KD_CHECK(t, !kd_state_is_valid(&s));
    s = st(m_man(101), NONE, NONE, 0, NONE, 1);
    KD_CHECK(t, !kd_state_is_valid(&s));
    s = st(m_auto(19), NONE, NONE, 0, NONE, 1);
    KD_CHECK(t, !kd_state_is_valid(&s));
    s = st(m_auto(81), NONE, NONE, 0, NONE, 1);
    KD_CHECK(t, !kd_state_is_valid(&s));
    s = st(m_off(), NONE, NONE, 0, NONE, 1);
    s.mode = kd_mode_fault(
        (kd_fault_reason_t)9); /* NOLINT(clang-analyzer-optin.core.EnumCastOutOfRange): deliberate invalid payload */
    KD_CHECK(t, !kd_state_is_valid(&s));
    s = st(m_off(), NONE, 0, 0, NONE, 1); /* pending with ID 0 */
    KD_CHECK(t, !kd_state_is_valid(&s));
    s = st(m_off(), NONE, NONE, 0, NONE, 0); /* next ID 0 */
    KD_CHECK(t, !kd_state_is_valid(&s));
    s = st(m_off(), NONE, NONE, 0, 100001, 1);
    KD_CHECK(t, !kd_state_is_valid(&s));
}

static void test_invalid_event_tag(kd_test_ctx_t *t) {
    const kd_state_t s = st(m_man(40), 40, NONE, 0, 300, 5);
    kd_event_t e = kd_event_reset();
    kd_decision_t d;
    e.tag = (kd_event_tag_t)42; /* NOLINT(clang-analyzer-optin.core.EnumCastOutOfRange): deliberate invalid tag */
    d = kd_lighting_decide(&s, &e);
    KD_CHECK(t, d.kind == KD_DECISION_ERROR);
    KD_CHECK(t, d.reason == KD_REASON_INVALID_EVENT_TAG);
    KD_CHECK(t, d.command.tag == KD_COMMAND_NO_CHANGE);
    KD_CHECK(t, state_eq(&d.next, &s));
}

/* ---- Unit: short sequences ---------------------------------------------------- */

static kd_state_t run(kd_test_ctx_t *t, kd_state_t s, kd_event_t e, kd_decision_kind_t kind, kd_command_t cmd) {
    const kd_decision_t d = kd_lighting_decide(&s, &e);
    KD_CHECK_MSG(t, d.kind == kind, "event %s: kind %s", kd_event_tag_name(e.tag), kd_decision_kind_name(d.kind));
    KD_CHECK_MSG(t, command_eq(&d.command, &cmd), "event %s: command %s", kd_event_tag_name(e.tag),
                 kd_command_tag_name(d.command.tag));
    return d.next;
}

/* LGT-004.3: after an input timeout a new sample does not switch the light on. */
static void test_no_auto_relight_after_timeout(kd_test_ctx_t *t) {
    kd_state_t s = st(m_auto(50), 50, NONE, 0, 500, 3);
    s = run(t, s, kd_event_input_timeout(), KD_DECISION_SAFE_SIDE, c_off(3));
    s = run(t, s, kd_event_ack_ok(3), KD_DECISION_ACCEPTED, c_none());
    s = run(t, s, kd_event_sample(800), KD_DECISION_ACCEPTED, c_none());
    KD_CHECK(t, s.mode.tag == KD_MODE_OFF);
    KD_CHECK(t, s.confirmed.known && (s.confirmed.value.percent == 0U));
}

/* LGT-005.6 / LGT-005.2: inputs keep changing, the pending SET is never replaced. */
static void test_pending_not_replaced(kd_test_ctx_t *t) {
    kd_state_t s = kd_state_initial();
    s = run(t, s, kd_event_req_auto(), KD_DECISION_ACCEPTED, c_set(1, 20));
    for (uint32_t lux = 100U; lux <= 900U; lux += 100U) {
        s = run(t, s, kd_event_sample(lux), KD_DECISION_ACCEPTED, c_none());
        KD_CHECK(t, s.pending.present && (s.pending.id.value == 1U));
    }
    s = run(t, s, kd_event_ack_timeout(1), KD_DECISION_SAFE_SIDE, c_off(2));
    KD_CHECK(t, (s.mode.tag == KD_MODE_FAULT) && (s.mode.as.fault == KD_FAULT_ACTUATOR_NO_RESPONSE));
}

/* LGT-003.4: FAULT off retry only on REQ_OFF; INPUT_TIMEOUT and responses issue nothing. */
static void test_fault_off_retry_only_on_request(kd_test_ctx_t *t) {
    kd_state_t s = st(m_man(40), 40, 5, 60, NONE, 6);
    s = run(t, s, kd_event_ack_fail(5), KD_DECISION_SAFE_SIDE, c_off(6));
    s = run(t, s, kd_event_ack_fail(6), KD_DECISION_SAFE_SIDE, c_none());
    s = run(t, s, kd_event_input_timeout(), KD_DECISION_SAFE_SIDE, c_none());
    s = run(t, s, kd_event_reset(), KD_DECISION_REJECTED, c_none());
    s = run(t, s, kd_event_req_off(), KD_DECISION_ACCEPTED, c_off(7));
    s = run(t, s, kd_event_ack_ok(7), KD_DECISION_ACCEPTED, c_none());
    s = run(t, s, kd_event_reset(), KD_DECISION_ACCEPTED, c_none());
    KD_CHECK(t, s.mode.tag == KD_MODE_OFF);
}

/*
 * LGT-003.4 (lighting.md section 6.4): in FAULT, INPUT_TIMEOUT, ACK_OK, ACK_FAIL and
 * ACK_TIMEOUT issue nothing whatever the pending command and confirmed output are.
 * The pending SET in FAULT is not reachable from the initial state; it is injected
 * to check the rule itself rather than the current reachable states.
 */
static void test_fault_rows_issue_nothing_for_any_pending(kd_test_ctx_t *t) {
    static const int32_t confirmed[] = {NONE, 0, 40, 100};
    for (uint32_t i = 0U; i < (uint32_t)(sizeof confirmed / sizeof confirmed[0]); ++i) {
        const kd_state_t with_set = st(m_fault_f(), confirmed[i], 9, 40, 300, 10);
        const kd_state_t without = st(m_fault_n(), confirmed[i], NONE, 0, 300, 10);
        const kd_event_t events[] = {
            kd_event_input_timeout(),
            kd_event_ack_ok(9),
            kd_event_ack_fail(9),
            kd_event_ack_timeout(9),
        };
        for (uint32_t k = 0U; k < (uint32_t)(sizeof events / sizeof events[0]); ++k) {
            const kd_decision_t d1 = kd_lighting_decide(&with_set, &events[k]);
            const kd_decision_t d2 = kd_lighting_decide(&without, &events[k]);
            KD_CHECK_MSG(t, d1.command.tag == KD_COMMAND_NO_CHANGE, "%s with pending SET",
                         kd_event_tag_name(events[k].tag));
            KD_CHECK_MSG(t, d2.command.tag == KD_COMMAND_NO_CHANGE, "%s without pending",
                         kd_event_tag_name(events[k].tag));
            KD_CHECK(t, d1.next.mode.tag == KD_MODE_FAULT);
            KD_CHECK(t, d2.next.mode.tag == KD_MODE_FAULT);
        }
    }
}

/* ---- Boundary ----------------------------------------------------------------- */

static void test_brightness_boundaries(kd_test_ctx_t *t) {
    static const uint32_t accepted[] = {0U, 1U, 99U, 100U};
    static const uint32_t rejected[] = {101U, 255U, 256U, 65535U, 65536U, UINT32_MAX};
    const kd_state_t s = st(m_off(), 0, NONE, 0, NONE, 1);
    kd_brightness_t b;
    for (uint32_t i = 0U; i < (uint32_t)(sizeof accepted / sizeof accepted[0]); ++i) {
        const kd_event_t e = kd_event_req_manual(accepted[i]);
        const kd_decision_t d = kd_lighting_decide(&s, &e);
        KD_CHECK(t, kd_brightness_from_raw(accepted[i], &b) && (b.percent == accepted[i]));
        KD_CHECK_MSG(t, d.kind == KD_DECISION_ACCEPTED, "brightness %" PRIu32, accepted[i]);
        KD_CHECK(t, (d.next.mode.tag == KD_MODE_MANUAL) && (d.next.mode.as.manual.percent == accepted[i]));
    }
    for (uint32_t i = 0U; i < (uint32_t)(sizeof rejected / sizeof rejected[0]); ++i) {
        const kd_event_t e = kd_event_req_manual(rejected[i]);
        const kd_decision_t d = kd_lighting_decide(&s, &e);
        KD_CHECK(t, !kd_brightness_from_raw(rejected[i], &b));
        KD_CHECK_MSG(t, (d.kind == KD_DECISION_ERROR) && (d.reason == KD_REASON_INVALID_BRIGHTNESS),
                     "brightness %" PRIu32, rejected[i]);
        KD_CHECK(t, state_eq(&d.next, &s) && (d.command.tag == KD_COMMAND_NO_CHANGE));
    }
    /* LGT-002.1: whole one-octet input range at the language boundary. */
    for (uint32_t raw = 0U; raw <= 255U; ++raw) {
        const kd_event_t e = kd_event_req_manual(raw);
        const kd_decision_t d = kd_lighting_decide(&s, &e);
        KD_CHECK_MSG(t, (d.kind == KD_DECISION_ERROR) == (raw > 100U), "brightness %" PRIu32, raw);
    }
    /* SET 100 and OFF for 0 (no SET 0). */
    {
        const kd_event_t e100 = kd_event_req_manual(100U);
        const kd_event_t e0 = kd_event_req_manual(0U);
        const kd_state_t unknown = st(m_off(), NONE, NONE, 0, NONE, 1);
        const kd_decision_t d100 = kd_lighting_decide(&s, &e100);
        const kd_decision_t d0 = kd_lighting_decide(&unknown, &e0);
        const kd_command_t set100 = c_set(1, 100);
        const kd_command_t off1 = c_off(1);
        KD_CHECK(t, command_eq(&d100.command, &set100));
        KD_CHECK(t, command_eq(&d0.command, &off1));
    }
}

static void test_lux_boundaries(kd_test_ctx_t *t) {
    const kd_state_t s = st(m_auto(20), 20, NONE, 0, NONE, 1);
    static const uint32_t accepted[] = {0U, 1U, 99999U, 100000U};
    static const uint32_t rejected[] = {100001U, 1000000U, UINT32_MAX};
    kd_lux_t l;
    for (uint32_t i = 0U; i < (uint32_t)(sizeof accepted / sizeof accepted[0]); ++i) {
        const kd_event_t e = kd_event_sample(accepted[i]);
        const kd_decision_t d = kd_lighting_decide(&s, &e);
        KD_CHECK(t, kd_lux_from_raw(accepted[i], &l));
        KD_CHECK_MSG(t, d.kind == KD_DECISION_ACCEPTED, "lux %" PRIu32, accepted[i]);
        KD_CHECK(t, d.next.last_lux.received && (d.next.last_lux.value.lux == accepted[i]));
    }
    for (uint32_t i = 0U; i < (uint32_t)(sizeof rejected / sizeof rejected[0]); ++i) {
        const kd_event_t e = kd_event_sample(rejected[i]);
        const kd_decision_t d = kd_lighting_decide(&s, &e);
        KD_CHECK(t, !kd_lux_from_raw(rejected[i], &l));
        KD_CHECK_MSG(t, (d.kind == KD_DECISION_ERROR) && (d.reason == KD_REASON_INVALID_SAMPLE), "lux %" PRIu32,
                     rejected[i]);
        KD_CHECK(t, state_eq(&d.next, &s));
    }
}

static void test_auto_conversion_boundaries(kd_test_ctx_t *t) {
    static const uint32_t lux[] = {0U, 16U, 17U, 999U, 1000U, 100000U};
    static const uint32_t expected[] = {20U, 20U, 21U, 79U, 80U, 80U};
    for (uint32_t i = 0U; i < (uint32_t)(sizeof lux / sizeof lux[0]); ++i) {
        kd_lux_t l;
        (void)kd_lux_from_raw(lux[i], &l);
        KD_CHECK_MSG(t, kd_auto_brightness(l).percent == expected[i], "lux %" PRIu32 " -> %u", lux[i],
                     (unsigned)kd_auto_brightness(l).percent);
    }
    /* REQ_AUTO without any sample uses 20 %. */
    {
        const kd_state_t s = kd_state_initial();
        const kd_event_t e = kd_event_req_auto();
        const kd_decision_t d = kd_lighting_decide(&s, &e);
        KD_CHECK(t, (d.next.mode.tag == KD_MODE_AUTO) && (d.next.mode.as.automatic.percent == 20U));
    }
}

static void test_command_id_boundaries(kd_test_ctx_t *t) {
    static const uint32_t ids[] = {0U, 1U, 65535U, 65536U, 65537U, UINT32_MAX};
    static const bool valid[] = {false, true, true, false, false, false};
    for (uint32_t i = 0U; i < (uint32_t)(sizeof ids / sizeof ids[0]); ++i) {
        /* A pending command whose ID equals the value modulo 65536 must not match. */
        const kd_state_t s =
            st(m_man(30), NONE, (int32_t)((ids[i] & 0xFFFFU) == 0U ? 1U : (ids[i] & 0xFFFFU)), 30, NONE, 2);
        const kd_event_t events[3] = {
            kd_event_ack_ok(ids[i]),
            kd_event_ack_fail(ids[i]),
            kd_event_ack_timeout(ids[i]),
        };
        kd_command_id_t id;
        KD_CHECK_MSG(t, kd_command_id_from_raw(ids[i], &id) == valid[i], "id %" PRIu32, ids[i]);
        for (uint32_t k = 0U; k < 3U; ++k) {
            const kd_decision_t d = kd_lighting_decide(&s, &events[k]);
            if (valid[i]) {
                KD_CHECK_MSG(t, d.kind != KD_DECISION_ERROR, "id %" PRIu32, ids[i]);
            } else {
                KD_CHECK_MSG(t, (d.kind == KD_DECISION_ERROR) && (d.reason == KD_REASON_INVALID_COMMAND_ID),
                             "id %" PRIu32 " event %s", ids[i], kd_event_tag_name(events[k].tag));
                KD_CHECK(t, state_eq(&d.next, &s));
            }
        }
    }
}

static void test_command_id_wrap(kd_test_ctx_t *t) {
    kd_state_t s = st(m_off(), 0, NONE, 0, NONE, 65535);
    s = run(t, s, kd_event_req_manual(10), KD_DECISION_ACCEPTED, c_set(65535, 10));
    KD_CHECK(t, s.next_command_id.value == 1U);
    s = run(t, s, kd_event_ack_ok(65535), KD_DECISION_ACCEPTED, c_none());
    s = run(t, s, kd_event_req_manual(20), KD_DECISION_ACCEPTED, c_set(1, 20));
    KD_CHECK(t, s.next_command_id.value == 2U);
}

static void test_recovery_condition_boundaries(kd_test_ctx_t *t) {
    const kd_event_t r = kd_event_reset();
    const kd_state_t ok = st(m_fault_f(), 0, NONE, 0, NONE, 3);
    const kd_state_t lit = st(m_fault_f(), 1, NONE, 0, NONE, 3);
    const kd_state_t unknown = st(m_fault_f(), NONE, NONE, 0, NONE, 3);
    const kd_state_t pending = st(m_fault_f(), 0, 2, 0, NONE, 3);
    KD_CHECK(t, kd_lighting_decide(&ok, &r).kind == KD_DECISION_ACCEPTED);
    KD_CHECK(t, kd_lighting_decide(&lit, &r).kind == KD_DECISION_REJECTED);
    KD_CHECK(t, kd_lighting_decide(&unknown, &r).kind == KD_DECISION_REJECTED);
    KD_CHECK(t, kd_lighting_decide(&pending, &r).kind == KD_DECISION_REJECTED);
}

static kd_notify_t note(kd_event_tag_t ev, kd_notify_kind_t kind, kd_decision_kind_t dec, uint32_t issued,
                        uint32_t event_id) {
    kd_notify_t n = {0};
    n.event = ev;
    n.kind = kind;
    n.decision = dec;
    n.issued = issued != 0U;
    n.issued_id.value = (uint16_t)issued;
    n.has_event_id = event_id != 0U;
    n.event_id_raw = event_id;
    return n;
}

static uint32_t tick(kd_test_ctx_t *t, kd_deadline_monitor_t *m, uint64_t at, kd_generated_t *g) {
    kd_deadline_monitor_t next;
    KD_CHECK(t, kd_deadline_tick(m, at, &next, g) == KD_DEADLINE_OK);
    *m = next;
    return g->count;
}

static void notify(kd_test_ctx_t *t, kd_deadline_monitor_t *m, uint64_t at, kd_notify_t n) {
    kd_deadline_monitor_t next;
    KD_CHECK(t, kd_deadline_notify(m, at, &n, &next) == KD_DEADLINE_OK);
    *m = next;
}

/* LGT-004.2: 499 ms no, 500 ms once; ERROR inputs do not move the origin. */
static void test_input_deadline_boundaries(kd_test_ctx_t *t) {
    kd_deadline_monitor_t m = kd_deadline_start(0U, KD_INPUT_DEADLINE_MS, KD_ACK_DEADLINE_MS);
    kd_generated_t g;
    KD_CHECK(t, tick(t, &m, 499U, &g) == 0U);
    KD_CHECK(t, tick(t, &m, 500U, &g) == 1U);
    KD_CHECK(t, g.events[0].tag == KD_EVENT_INPUT_TIMEOUT);
    KD_CHECK(t, tick(t, &m, 5000U, &g) == 0U); /* once per origin */
    notify(t, &m, 6000U, note(KD_EVENT_REQ_MANUAL, KD_NOTIFY_REQUEST, KD_DECISION_ERROR, 0U, 0U));
    notify(t, &m, 6000U, note(KD_EVENT_SAMPLE, KD_NOTIFY_SAMPLE, KD_DECISION_ERROR, 0U, 0U));
    KD_CHECK(t, tick(t, &m, 7000U, &g) == 0U); /* ERROR did not restart the deadline */
    notify(t, &m, 7000U, note(KD_EVENT_REQ_AUTO, KD_NOTIFY_REQUEST, KD_DECISION_REJECTED, 0U, 0U));
    KD_CHECK(t, tick(t, &m, 7499U, &g) == 0U);
    KD_CHECK(t, tick(t, &m, 7500U, &g) == 1U);
    notify(t, &m, 7600U, note(KD_EVENT_INPUT_TIMEOUT, KD_NOTIFY_OTHER, KD_DECISION_SAFE_SIDE, 0U, 0U));
    KD_CHECK(t, tick(t, &m, 9000U, &g) == 0U); /* OTHER does not restart it */
}

/* LGT-005.6: 199 ms no, 200 ms once; a response at 200 ms stops the deadline first. */
static void test_ack_deadline_boundaries(kd_test_ctx_t *t) {
    kd_deadline_monitor_t m = kd_deadline_start(0U, KD_INPUT_DEADLINE_MS, KD_ACK_DEADLINE_MS);
    kd_generated_t g;
    notify(t, &m, 0U, note(KD_EVENT_REQ_MANUAL, KD_NOTIFY_REQUEST, KD_DECISION_ACCEPTED, 1U, 0U));
    KD_CHECK(t, tick(t, &m, 199U, &g) == 0U);
    notify(t, &m, 200U, note(KD_EVENT_ACK_OK, KD_NOTIFY_OTHER, KD_DECISION_ACCEPTED, 0U, 1U));
    KD_CHECK(t, tick(t, &m, 200U, &g) == 0U);
    notify(t, &m, 300U, note(KD_EVENT_REQ_MANUAL, KD_NOTIFY_REQUEST, KD_DECISION_ACCEPTED, 2U, 0U));
    KD_CHECK(t, tick(t, &m, 499U, &g) == 0U);
    KD_CHECK(t, tick(t, &m, 500U, &g) == 1U);
    KD_CHECK(t, (g.events[0].tag == KD_EVENT_ACK_TIMEOUT) && (g.events[0].id.value == 2U));
    KD_CHECK(t, tick(t, &m, 700U, &g) == 0U); /* generated once */
    /* ACK_FAIL with an IGNORED decision still stops the deadline of its ID. */
    notify(t, &m, 700U, note(KD_EVENT_REQ_OFF, KD_NOTIFY_REQUEST, KD_DECISION_ACCEPTED, 3U, 0U));
    notify(t, &m, 750U, note(KD_EVENT_ACK_FAIL, KD_NOTIFY_OTHER, KD_DECISION_IGNORED, 0U, 3U));
    KD_CHECK(t, tick(t, &m, 1199U, &g) == 0U);
    KD_CHECK(t, tick(t, &m, 1200U, &g) == 1U); /* only the input deadline (origin 700) */
    KD_CHECK(t, g.events[0].tag == KD_EVENT_INPUT_TIMEOUT);
}

static void test_deadline_input_errors(kd_test_ctx_t *t) {
    kd_deadline_monitor_t m = kd_deadline_start(100U, KD_INPUT_DEADLINE_MS, KD_ACK_DEADLINE_MS);
    kd_deadline_monitor_t next;
    kd_generated_t g;
    kd_notify_t n = note(KD_EVENT_REQ_OFF, KD_NOTIFY_REQUEST, KD_DECISION_ACCEPTED, 1U, 0U);
    /* Time going backwards is an input error and generates nothing. */
    KD_CHECK(t, kd_deadline_tick(&m, 99U, &next, &g) == KD_DEADLINE_ERR_TIME_REVERSED);
    KD_CHECK(t, g.count == 0U);
    KD_CHECK(t, kd_deadline_notify(&m, 50U, &n, &next) == KD_DEADLINE_ERR_TIME_REVERSED);
    /* Capacity: the fifth concurrent response deadline is refused, not dropped. */
    for (uint32_t i = 1U; i <= KD_ACK_TIMER_SLOTS; ++i) {
        n.issued_id.value = (uint16_t)i;
        notify(t, &m, 100U, n);
    }
    n.issued_id.value = 99U;
    KD_CHECK(t, kd_deadline_notify(&m, 100U, &n, &next) == KD_DEADLINE_ERR_CAPACITY);
    /* Generated events are ordered by due time. */
    KD_CHECK(t, tick(t, &m, 600U, &g) == KD_ACK_TIMER_SLOTS + 1U);
    for (uint32_t i = 1U; i < g.count; ++i) {
        KD_CHECK(t, g.events[i - 1U].due_ms <= g.events[i].due_ms);
    }
}

/* ---- Property tests ------------------------------------------------------------ */

typedef struct {
    uint64_t s;
} rng_t;

static uint64_t rng_next(rng_t *r) {
    /* xorshift64* (Vigna). Deterministic for a given seed. */
    r->s ^= r->s >> 12U;
    r->s ^= r->s << 25U;
    r->s ^= r->s >> 27U;
    return r->s * 2685821657736338717ULL;
}

static uint32_t rng_below(rng_t *r, uint32_t n) {
    return (uint32_t)(rng_next(r) % (uint64_t)n);
}

static uint64_t prop_seed(void) {
    const char *env = getenv("KD_PROP_SEED");
    if (env != NULL) {
        char *end = NULL;
        const unsigned long long v = strtoull(env, &end, 10);
        if ((end != NULL) && (*end == '\0') && (v != 0ULL)) {
            return (uint64_t)v;
        }
    }
    return 0x4B44E0502ULL; /* fixed default */
}

static uint32_t pick(rng_t *r, const uint32_t *values, uint32_t n) {
    return values[rng_below(r, n)];
}

/* Random event biased towards boundaries and towards the pending / last IDs. */
static kd_event_t random_event(rng_t *r, const kd_state_t *s) {
    static const uint32_t brightness[] = {0U, 1U, 50U, 99U, 100U, 101U, 255U, 256U, UINT32_MAX};
    static const uint32_t lux[] = {0U, 16U, 17U, 500U, 999U, 1000U, 100000U, 100001U, UINT32_MAX};
    uint32_t id;
    switch (rng_below(r, 4U)) {
    case 0U:
        id = s->pending.present ? s->pending.id.value : 1U;
        break;
    case 1U:
        id = (uint32_t)s->next_command_id.value;
        break;
    case 2U: {
        static const uint32_t special[] = {0U, 1U, 65535U, 65536U, UINT32_MAX};
        id = pick(r, special, 5U);
        break;
    }
    default:
        id = rng_below(r, 70000U);
        break;
    }
    switch (rng_below(r, 9U)) {
    case 0U:
        return kd_event_req_off();
    case 1U:
        return kd_event_req_manual(rng_below(r, 2U) == 0U ? rng_below(r, 120U) : pick(r, brightness, 9U));
    case 2U:
        return kd_event_req_auto();
    case 3U:
        return kd_event_sample(rng_below(r, 2U) == 0U ? rng_below(r, 2000U) : pick(r, lux, 9U));
    case 4U:
        return kd_event_input_timeout();
    case 5U:
        return kd_event_ack_ok(id);
    case 6U:
        return kd_event_ack_fail(id);
    case 7U:
        return kd_event_ack_timeout(id);
    default:
        return kd_event_reset();
    }
}

static bool is_ack_event(kd_event_tag_t tag) {
    return (tag == KD_EVENT_ACK_OK) || (tag == KD_EVENT_ACK_FAIL) || (tag == KD_EVENT_ACK_TIMEOUT);
}

static bool event_matches_pending(const kd_state_t *s, const kd_event_t *e) {
    return is_ack_event(e->tag) && s->pending.present && (e->as.command_id_raw == (uint32_t)s->pending.id.value);
}

#define PROP_SEQUENCES 400U
#define PROP_STEPS     200U

/*
 * Invariants checked after every random event (requirement IDs in brackets):
 *  P1 determinism: the same state and event give the same decision [VFY-01]
 *  P2 the next state is valid; a FAULT payload exists [LGT-001.1, LGT-001.2]
 *  P3 ERROR / REJECTED / IGNORED leave state unchanged, no command [LGT-004.4, LGT-005.3]
 *  P4 no command while a pending command remains unresolved [LGT-005.2]
 *  P5 in FAULT only REQ_OFF issues a command [LGT-003.4]
 *  P6 FAULT is left only by an accepted RESET under the recovery condition [LGT-003.1, LGT-003.2]
 *  P7 FAULT is entered only by a matching ACK_FAIL / ACK_TIMEOUT, with an OFF command [LGT-003.3]
 *  P8 confirmed output changes only on a matching response [LGT-005.1, LGT-005.4]
 *  P9 issued IDs are never 0 and follow next_command_id with wrap 65535 -> 1 [LGT-005.2]
 *  P10 a response or timeout matching the pending command is never IGNORED [LGT-005.6]
 *  P11 SET carries 1..100; target 0 gives OFF [LGT-002.1]
 *  P12 INPUT_TIMEOUT is always SAFE_SIDE and leaves the mode OFF or FAULT [LGT-004.1]
 */
static void test_property_invariants(kd_test_ctx_t *t) {
    const uint64_t seed = prop_seed();
    rng_t r;
    r.s = seed;
    for (uint32_t seq = 0U; seq < PROP_SEQUENCES; ++seq) {
        kd_state_t s = kd_state_initial();
        if (rng_below(&r, 4U) == 0U) {
            s.next_command_id.value = (uint16_t)(65530U + rng_below(&r, 6U)); /* exercise the wrap */
        }
        for (uint32_t step = 0U; step < PROP_STEPS; ++step) {
            const kd_event_t e = random_event(&r, &s);
            const kd_decision_t d = kd_lighting_decide(&s, &e);
            const kd_decision_t again = kd_lighting_decide(&s, &e);
            const bool matching = event_matches_pending(&s, &e);
            const bool issued = d.command.tag != KD_COMMAND_NO_CHANGE;
            const uint32_t before_failures = t->failures;

            KD_CHECK(t, decision_eq(&d, &again));    /* P1 */
            KD_CHECK(t, kd_state_is_valid(&d.next)); /* P2 */
            if ((d.kind == KD_DECISION_ERROR) || (d.kind == KD_DECISION_REJECTED) || (d.kind == KD_DECISION_IGNORED)) {
                KD_CHECK(t, state_eq(&d.next, &s) && !issued); /* P3 */
            }
            if (s.pending.present && !matching) {
                KD_CHECK(t, !issued); /* P4 */
            }
            if ((s.mode.tag == KD_MODE_FAULT) && issued) {
                KD_CHECK(t, e.tag == KD_EVENT_REQ_OFF); /* P5 */
            }
            if ((s.mode.tag == KD_MODE_FAULT) && (d.next.mode.tag != KD_MODE_FAULT)) {
                KD_CHECK(t, (e.tag == KD_EVENT_RESET) && (d.kind == KD_DECISION_ACCEPTED) && !s.pending.present &&
                                s.confirmed.known && (s.confirmed.value.percent == 0U) &&
                                (d.next.mode.tag == KD_MODE_OFF)); /* P6 */
            }
            if ((s.mode.tag != KD_MODE_FAULT) && (d.next.mode.tag == KD_MODE_FAULT)) {
                KD_CHECK(t, matching && ((e.tag == KD_EVENT_ACK_FAIL) || (e.tag == KD_EVENT_ACK_TIMEOUT)) &&
                                (d.command.tag == KD_COMMAND_OFF)); /* P7 */
            }
            if ((s.confirmed.known != d.next.confirmed.known) ||
                (s.confirmed.known && (s.confirmed.value.percent != d.next.confirmed.value.percent))) {
                KD_CHECK(t, matching); /* P8 */
                if (e.tag == KD_EVENT_ACK_OK) {
                    KD_CHECK(t, d.next.confirmed.known &&
                                    (d.next.confirmed.value.percent == s.pending.brightness.percent));
                } else {
                    KD_CHECK(t, !d.next.confirmed.known);
                }
            }
            if (issued) {
                const uint32_t expected_next =
                    (s.next_command_id.value == 65535U) ? 1U : ((uint32_t)s.next_command_id.value + 1U);
                KD_CHECK(t, (d.command.id.value != 0U) && (d.command.id.value == s.next_command_id.value)); /* P9 */
                KD_CHECK(t, d.next.next_command_id.value == expected_next);
                KD_CHECK(t, d.next.pending.present && (d.next.pending.id.value == d.command.id.value));
                if (d.command.tag == KD_COMMAND_SET) {
                    KD_CHECK(t,
                             (d.command.brightness.percent >= 1U) && (d.command.brightness.percent <= 100U)); /* P11 */
                } else {
                    KD_CHECK(t, d.next.pending.brightness.percent == 0U);
                }
            } else {
                KD_CHECK(t, d.next.next_command_id.value == s.next_command_id.value);
            }
            if (matching) {
                KD_CHECK(t, d.kind != KD_DECISION_IGNORED); /* P10 */
            }
            if (e.tag == KD_EVENT_INPUT_TIMEOUT) {
                KD_CHECK(t, (d.kind == KD_DECISION_SAFE_SIDE) &&
                                ((d.next.mode.tag == KD_MODE_OFF) || (d.next.mode.tag == KD_MODE_FAULT))); /* P12 */
            }
            if (t->failures != before_failures) {
                (void)fprintf(stderr,
                              "  replay: KD_PROP_SEED=%" PRIu64 " sequence %" PRIu32 " step %" PRIu32 " event %s\n",
                              seed, seq, step, kd_event_tag_name(e.tag));
                return;
            }
            s = d.next;
        }
    }
}

/* LGT-002.4: every lux value 0..100000 maps into 20..80, monotonically. */
static void test_property_auto_range_exhaustive(kd_test_ctx_t *t) {
    uint32_t previous = 0U;
    uint32_t bad = 0U;
    for (uint32_t raw = 0U; raw <= KD_LUX_MAX; ++raw) {
        kd_lux_t l;
        uint32_t v;
        (void)kd_lux_from_raw(raw, &l);
        v = kd_auto_brightness(l).percent;
        if ((v < 20U) || (v > 80U) || (v < previous) || (v != (20U + ((60U * (raw < 1000U ? raw : 1000U)) / 1000U)))) {
            bad += 1U;
        }
        previous = v;
    }
    KD_CHECK_MSG(t, bad == 0U, "%" PRIu32 " lux values out of rule", bad);
}

/*
 * Deadline monitor properties over random notify / tick sequences:
 *  D1 each issued ID produces at most one ACK_TIMEOUT per start, never after its response
 *  D2 at most one INPUT_TIMEOUT per input origin, and only when elapsed >= 500 ms
 *  D3 generated events are ordered by due time
 */
static void test_property_deadline_monitor(kd_test_ctx_t *t) {
    const uint64_t seed = prop_seed() ^ 0xD15EA5EULL;
    rng_t r;
    r.s = seed;
    for (uint32_t seq = 0U; seq < PROP_SEQUENCES; ++seq) {
        kd_deadline_monitor_t m = kd_deadline_start(0U, KD_INPUT_DEADLINE_MS, KD_ACK_DEADLINE_MS);
        uint64_t now = 0U;
        uint64_t origin = 0U;
        bool input_generated = false;
        bool live = false; /* model: one outstanding command at a time */
        uint32_t live_id = 0U;
        uint64_t live_start = 0U;
        uint32_t next_id = 1U;
        const uint32_t before_failures = t->failures;
        for (uint32_t step = 0U; step < PROP_STEPS; ++step) {
            now += rng_below(&r, 260U);
            if (rng_below(&r, 2U) == 0U) {
                kd_generated_t g;
                const uint32_t n = tick(t, &m, now, &g);
                uint32_t inputs = 0U;
                for (uint32_t i = 0U; i < n; ++i) {
                    if (i > 0U) {
                        KD_CHECK(t, g.events[i - 1U].due_ms <= g.events[i].due_ms); /* D3 */
                    }
                    if (g.events[i].tag == KD_EVENT_INPUT_TIMEOUT) {
                        inputs += 1U;
                        KD_CHECK(t, !input_generated && ((now - origin) >= KD_INPUT_DEADLINE_MS)); /* D2 */
                        input_generated = true;
                    } else {
                        KD_CHECK(t, live && (g.events[i].id.value == live_id) &&
                                        ((now - live_start) >= KD_ACK_DEADLINE_MS)); /* D1 */
                        live = false;
                    }
                }
                KD_CHECK(t, inputs <= 1U);
                KD_CHECK(t, input_generated == ((now - origin) >= KD_INPUT_DEADLINE_MS));
                KD_CHECK(t, !live || ((now - live_start) < KD_ACK_DEADLINE_MS));
            } else {
                const uint32_t choice = rng_below(&r, 4U);
                kd_notify_t n;
                if ((choice == 0U) && !live) {
                    n = note(KD_EVENT_REQ_MANUAL, KD_NOTIFY_REQUEST, KD_DECISION_ACCEPTED, next_id, 0U);
                    live = true;
                    live_id = next_id;
                    live_start = now;
                    next_id = (next_id == 65535U) ? 1U : (next_id + 1U);
                    origin = now;
                    input_generated = false;
                } else if ((choice == 1U) && live) {
                    n = note(KD_EVENT_ACK_OK, KD_NOTIFY_OTHER, KD_DECISION_ACCEPTED, 0U, live_id);
                    live = false;
                } else if (choice == 2U) {
                    n = note(KD_EVENT_SAMPLE, KD_NOTIFY_SAMPLE, KD_DECISION_ERROR, 0U, 0U);
                } else {
                    n = note(KD_EVENT_SAMPLE, KD_NOTIFY_SAMPLE, KD_DECISION_ACCEPTED, 0U, 0U);
                    origin = now;
                    input_generated = false;
                }
                notify(t, &m, now, n);
            }
            if (t->failures != before_failures) {
                (void)fprintf(stderr,
                              "  replay: KD_PROP_SEED=%" PRIu64 " (monitor) sequence %" PRIu32 " step %" PRIu32 "\n",
                              prop_seed(), seq, step);
                return;
            }
        }
    }
}

/* ---- Runner ------------------------------------------------------------------- */

static const char *tier_name(kd_test_tier_t tier) {
    switch (tier) {
    case KD_TIER_UNIT:
        return "unit";
    case KD_TIER_BOUNDARY:
        return "boundary";
    case KD_TIER_PROPERTY:
        return "property";
    default:
        return "?";
    }
}

int main(void) {
    static const kd_test_case_t cases[] = {
        {
            "transition_rows_T001_T069",
            KD_TIER_UNIT,
            "LGT-001.1,LGT-001.2,LGT-002.1,LGT-002.3,LGT-002.4,LGT-003.1,LGT-003.2,LGT-003.3,LGT-003.4,LGT-004.1,"
            "LGT-004.4,LGT-005.1,LGT-005.2,LGT-005.3,LGT-005.4,LGT-005.5,LGT-005.6",
            test_transition_rows,
        },
        {"mode_tagged_union_and_validity", KD_TIER_UNIT, "LGT-001.1,LGT-001.2", test_mode_tagged_union},
        {"invalid_event_tag_is_error", KD_TIER_UNIT, "LGT-004.4", test_invalid_event_tag},
        {"no_auto_relight_after_timeout", KD_TIER_UNIT, "LGT-004.3,LGT-004.1", test_no_auto_relight_after_timeout},
        {"pending_not_replaced_until_timeout", KD_TIER_UNIT, "LGT-005.2,LGT-005.6", test_pending_not_replaced},
        {
            "fault_off_retry_only_on_request",
            KD_TIER_UNIT,
            "LGT-003.2,LGT-003.4,LGT-005.4",
            test_fault_off_retry_only_on_request,
        },
        {
            "fault_rows_issue_nothing_for_any_pending",
            KD_TIER_UNIT,
            "LGT-003.4",
            test_fault_rows_issue_nothing_for_any_pending,
        },
        {"brightness_0_100_101_255_u32max", KD_TIER_BOUNDARY, "LGT-002.1,LGT-002.2", test_brightness_boundaries},
        {"lux_0_100000_100001", KD_TIER_BOUNDARY, "LGT-002.3", test_lux_boundaries},
        {"auto_conversion_0_16_17_999_1000_100000", KD_TIER_BOUNDARY, "LGT-002.4", test_auto_conversion_boundaries},
        {"command_id_0_1_65535_65536", KD_TIER_BOUNDARY, "LGT-005.5", test_command_id_boundaries},
        {"command_id_wrap_65535_to_1", KD_TIER_BOUNDARY, "LGT-005.2", test_command_id_wrap},
        {"recovery_condition_boundaries", KD_TIER_BOUNDARY, "LGT-003.2", test_recovery_condition_boundaries},
        {"input_deadline_499_500", KD_TIER_BOUNDARY, "LGT-004.2", test_input_deadline_boundaries},
        {"ack_deadline_199_200", KD_TIER_BOUNDARY, "LGT-005.6,LGT-004.2", test_ack_deadline_boundaries},
        {"deadline_time_reversal_and_capacity", KD_TIER_BOUNDARY, "LGT-004.2", test_deadline_input_errors},
        {
            "invariants_random_sequences",
            KD_TIER_PROPERTY,
            "LGT-001.1,LGT-001.2,LGT-002.1,LGT-003.1,LGT-003.2,LGT-003.3,LGT-003.4,LGT-004.1,LGT-004.4,LGT-005.1,"
            "LGT-005.2,LGT-005.3,LGT-005.4,LGT-005.6",
            test_property_invariants,
        },
        {"auto_brightness_all_lux", KD_TIER_PROPERTY, "LGT-002.4", test_property_auto_range_exhaustive},
        {
            "deadline_monitor_random_sequences",
            KD_TIER_PROPERTY,
            "LGT-004.2,LGT-005.6",
            test_property_deadline_monitor,
        },
    };
    const uint32_t n = (uint32_t)(sizeof cases / sizeof cases[0]);
    uint32_t failed = 0U;
    uint32_t checks = 0U;

    (void)printf("baseline-a-c tests (property seed %" PRIu64 ")\n", prop_seed());
    for (uint32_t i = 0U; i < n; ++i) {
        kd_test_ctx_t ctx = {cases[i].name, 0U, 0U};
        cases[i].fn(&ctx);
        checks += ctx.checks;
        (void)printf("%s %-9s %-42s %6" PRIu32 " checks  [%s]\n", (ctx.failures == 0U) ? "ok  " : "FAIL",
                     tier_name(cases[i].tier), cases[i].name, ctx.checks, cases[i].requirements);
        if (ctx.failures != 0U) {
            failed += 1U;
        }
    }
    (void)printf("summary: %" PRIu32 " tests, %" PRIu32 " failed, %" PRIu32 " checks\n", n, failed, checks);
    return (failed == 0U) ? 0 : 1;
}

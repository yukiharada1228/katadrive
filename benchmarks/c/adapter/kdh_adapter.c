/*
 * Baseline A (Issue E05-02): KDH/1 adapter for kd-harness.
 *
 * Protocol: docs/development/harness.md section 3. The adapter only converts
 * text lines to calls of kd_lighting_decide / kd_deadline_* and their results
 * back to text. It makes no lighting decision, never reads the golden files,
 * and never truncates, rounds or clamps a value: a number that does not fit
 * the 32-bit raw event field is answered with ERROR (section 3.6).
 *
 * All adapter state lives in main()'s stack frame (no global mutable state,
 * no dynamic memory).
 */
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "kd_deadline.h"
#include "kd_lighting.h"

#define LINE_CAP   1024U
#define FIELDS_CAP 16U
#define OUT_CAP    512U

typedef struct {
    char *at[FIELDS_CAP];
    uint32_t count;
} fields_t;

/* Split buf in place on single spaces. Returns false on too many fields. */
static bool split(char *buf, fields_t *f) {
    char *p = buf;
    f->count = 0U;
    while (*p != '\0') {
        if (f->count >= FIELDS_CAP) {
            return false;
        }
        f->at[f->count] = p;
        f->count += 1U;
        while ((*p != '\0') && (*p != ' ')) {
            ++p;
        }
        if (*p == ' ') {
            *p = '\0';
            ++p;
        }
    }
    return true;
}

/* Strict non-negative decimal into 64 bits. Rejects signs, blanks, overflow. */
static bool parse_u64(const char *s, uint64_t *out) {
    uint64_t v = 0U;
    if (*s == '\0') {
        return false;
    }
    for (const char *p = s; *p != '\0'; ++p) {
        uint64_t digit;
        if ((*p < '0') || (*p > '9')) {
            return false;
        }
        digit = (uint64_t)(*p - '0');
        if (v > ((UINT64_MAX - digit) / 10U)) {
            return false;
        }
        v = (v * 10U) + digit;
    }
    *out = v;
    return true;
}

static bool is_none(const char *s) {
    return strcmp(s, "-") == 0;
}

static void emit(const char *line) {
    (void)fputs(line, stdout);
    (void)fputc('\n', stdout);
    (void)fflush(stdout);
}

static int fail(const char *what, const char *detail) {
    (void)fprintf(stderr, "kdh_adapter: %s%s\n", what, detail);
    return 2;
}

static bool event_tag_from_name(const char *name, kd_event_tag_t *out) {
    static const kd_event_tag_t all[] = {
        KD_EVENT_REQ_OFF, KD_EVENT_REQ_MANUAL, KD_EVENT_REQ_AUTO,    KD_EVENT_SAMPLE, KD_EVENT_INPUT_TIMEOUT,
        KD_EVENT_ACK_OK,  KD_EVENT_ACK_FAIL,   KD_EVENT_ACK_TIMEOUT, KD_EVENT_RESET,
    };
    for (uint32_t i = 0U; i < (uint32_t)(sizeof all / sizeof all[0]); ++i) {
        if (strcmp(name, kd_event_tag_name(all[i])) == 0) {
            *out = all[i];
            return true;
        }
    }
    return false;
}

static bool event_takes_value(kd_event_tag_t tag) {
    return (tag == KD_EVENT_REQ_MANUAL) || (tag == KD_EVENT_SAMPLE) || (tag == KD_EVENT_ACK_OK) ||
           (tag == KD_EVENT_ACK_FAIL) || (tag == KD_EVENT_ACK_TIMEOUT);
}

static kd_event_t make_event(kd_event_tag_t tag, uint32_t raw) {
    switch (tag) {
    case KD_EVENT_REQ_MANUAL:
        return kd_event_req_manual(raw);
    case KD_EVENT_SAMPLE:
        return kd_event_sample(raw);
    case KD_EVENT_ACK_OK:
        return kd_event_ack_ok(raw);
    case KD_EVENT_ACK_FAIL:
        return kd_event_ack_fail(raw);
    case KD_EVENT_ACK_TIMEOUT:
        return kd_event_ack_timeout(raw);
    case KD_EVENT_REQ_AUTO:
        return kd_event_req_auto();
    case KD_EVENT_INPUT_TIMEOUT:
        return kd_event_input_timeout();
    case KD_EVENT_RESET:
        return kd_event_reset();
    case KD_EVENT_REQ_OFF:
    default:
        return kd_event_req_off();
    }
}

/* ---- State <-> text (7 fields, harness.md section 3.3) ---------------------- */

static void format_state(const kd_state_t *s, char *buf, size_t cap) {
    char param[32];
    char confirmed[16];
    char pid[16];
    char pb[16];
    char lux[16];
    switch (s->mode.tag) {
    case KD_MODE_MANUAL:
        (void)snprintf(param, sizeof param, "%u", (unsigned)s->mode.as.manual.percent);
        break;
    case KD_MODE_AUTO:
        (void)snprintf(param, sizeof param, "%u", (unsigned)s->mode.as.automatic.percent);
        break;
    case KD_MODE_FAULT:
        (void)snprintf(param, sizeof param, "%s", kd_fault_reason_name(s->mode.as.fault));
        break;
    case KD_MODE_OFF:
    default:
        (void)snprintf(param, sizeof param, "-");
        break;
    }
    if (s->confirmed.known) {
        (void)snprintf(confirmed, sizeof confirmed, "%u", (unsigned)s->confirmed.value.percent);
    } else {
        (void)snprintf(confirmed, sizeof confirmed, "-");
    }
    if (s->pending.present) {
        (void)snprintf(pid, sizeof pid, "%u", (unsigned)s->pending.id.value);
        (void)snprintf(pb, sizeof pb, "%u", (unsigned)s->pending.brightness.percent);
    } else {
        (void)snprintf(pid, sizeof pid, "-");
        (void)snprintf(pb, sizeof pb, "-");
    }
    if (s->last_lux.received) {
        (void)snprintf(lux, sizeof lux, "%" PRIu32, s->last_lux.value.lux);
    } else {
        (void)snprintf(lux, sizeof lux, "-");
    }
    (void)snprintf(buf, cap, "%s %s %s %s %s %s %u", kd_mode_tag_name(s->mode.tag), param, confirmed, pid, pb, lux,
                   (unsigned)s->next_command_id.value);
}

static bool parse_u32_field(const char *s, uint32_t *out) {
    uint64_t v;
    if (!parse_u64(s, &v) || (v > UINT32_MAX)) {
        return false;
    }
    *out = (uint32_t)v;
    return true;
}

/* INIT fields 1..7 -> state. Returns false for any value the type cannot hold. */
static bool parse_state(char *const *f, kd_state_t *out) {
    kd_state_t s = kd_state_initial();
    uint32_t raw;
    if (strcmp(f[0], "OFF") == 0) {
        if (!is_none(f[1])) {
            return false;
        }
        s.mode = kd_mode_off();
    } else if ((strcmp(f[0], "MANUAL") == 0) || (strcmp(f[0], "AUTO") == 0)) {
        kd_brightness_t b;
        if (!parse_u32_field(f[1], &raw) || !kd_brightness_from_raw(raw, &b)) {
            return false;
        }
        s.mode = (f[0][0] == 'M') ? kd_mode_manual(b) : kd_mode_auto(b);
    } else if (strcmp(f[0], "FAULT") == 0) {
        if (strcmp(f[1], kd_fault_reason_name(KD_FAULT_ACTUATOR_FAILED)) == 0) {
            s.mode = kd_mode_fault(KD_FAULT_ACTUATOR_FAILED);
        } else if (strcmp(f[1], kd_fault_reason_name(KD_FAULT_ACTUATOR_NO_RESPONSE)) == 0) {
            s.mode = kd_mode_fault(KD_FAULT_ACTUATOR_NO_RESPONSE);
        } else {
            return false;
        }
    } else {
        return false;
    }
    if (!is_none(f[2])) {
        if (!parse_u32_field(f[2], &raw) || !kd_brightness_from_raw(raw, &s.confirmed.value)) {
            return false;
        }
        s.confirmed.known = true;
    }
    if (is_none(f[3]) != is_none(f[4])) {
        return false;
    }
    if (!is_none(f[3])) {
        if (!parse_u32_field(f[3], &raw) || !kd_command_id_from_raw(raw, &s.pending.id)) {
            return false;
        }
        if (!parse_u32_field(f[4], &raw) || !kd_brightness_from_raw(raw, &s.pending.brightness)) {
            return false;
        }
        s.pending.present = true;
    }
    if (!is_none(f[5])) {
        if (!parse_u32_field(f[5], &raw) || !kd_lux_from_raw(raw, &s.last_lux.value)) {
            return false;
        }
        s.last_lux.received = true;
    }
    if (!parse_u32_field(f[6], &raw) || !kd_command_id_from_raw(raw, &s.next_command_id)) {
        return false;
    }
    if (!kd_state_is_valid(&s)) {
        return false;
    }
    *out = s;
    return true;
}

static void format_command(const kd_command_t *c, char *buf, size_t cap) {
    switch (c->tag) {
    case KD_COMMAND_SET:
        (void)snprintf(buf, cap, "SET %u %u", (unsigned)c->id.value, (unsigned)c->brightness.percent);
        break;
    case KD_COMMAND_OFF:
        (void)snprintf(buf, cap, "OFF %u -", (unsigned)c->id.value);
        break;
    case KD_COMMAND_NO_CHANGE:
    default:
        (void)snprintf(buf, cap, "NO_CHANGE - -");
        break;
    }
}

/* ---- Deadline monitor lines ------------------------------------------------ */

static bool notify_kind_from_name(const char *name, kd_notify_kind_t *out) {
    if (strcmp(name, "REQUEST") == 0) {
        *out = KD_NOTIFY_REQUEST;
    } else if (strcmp(name, "SAMPLE") == 0) {
        *out = KD_NOTIFY_SAMPLE;
    } else if (strcmp(name, "OTHER") == 0) {
        *out = KD_NOTIFY_OTHER;
    } else {
        return false;
    }
    return true;
}

static bool decision_from_name(const char *name, kd_decision_kind_t *out) {
    static const kd_decision_kind_t all[] = {
        KD_DECISION_ACCEPTED, KD_DECISION_SAFE_SIDE, KD_DECISION_REJECTED, KD_DECISION_IGNORED, KD_DECISION_ERROR,
    };
    for (uint32_t i = 0U; i < (uint32_t)(sizeof all / sizeof all[0]); ++i) {
        if (strcmp(name, kd_decision_kind_name(all[i])) == 0) {
            *out = all[i];
            return true;
        }
    }
    return false;
}

/* NOTIFY <seq> <t_ms> <event> <event_kind> <decision> <issued_command_id> <event_command_id> */
static bool parse_notify(char *const *f, uint64_t *t_ms, kd_notify_t *n) {
    kd_notify_t v = {0};
    uint32_t raw;
    if (!parse_u64(f[2], t_ms) || !event_tag_from_name(f[3], &v.event) || !notify_kind_from_name(f[4], &v.kind) ||
        !decision_from_name(f[5], &v.decision)) {
        return false;
    }
    if (!is_none(f[6])) {
        if (!parse_u32_field(f[6], &raw) || !kd_command_id_from_raw(raw, &v.issued_id)) {
            return false;
        }
        v.issued = true;
    }
    if (!is_none(f[7])) {
        if (!parse_u32_field(f[7], &raw)) {
            return false;
        }
        v.has_event_id = true;
        v.event_id_raw = raw;
    }
    *n = v;
    return true;
}

/* ---- Main loop ------------------------------------------------------------- */

int main(void) {
    char line[LINE_CAP];
    char out[OUT_CAP];
    fields_t f;
    kd_state_t state = kd_state_initial();
    kd_deadline_monitor_t monitor = kd_deadline_start(0U, KD_INPUT_DEADLINE_MS, KD_ACK_DEADLINE_MS);

    emit("KDH 1 baseline-a-c decision deadline state inject wide");

    while (fgets(line, (int)sizeof line, stdin) != NULL) {
        size_t len = strlen(line);
        while ((len > 0U) && ((line[len - 1U] == '\n') || (line[len - 1U] == '\r'))) {
            line[len - 1U] = '\0';
            --len;
        }
        if (!split(line, &f) || (f.count == 0U)) {
            return fail("malformed line", "");
        }
        if ((strcmp(f.at[0], "BEGIN") == 0) && (f.count == 3U) && (strcmp(f.at[1], "decision") == 0)) {
            state = kd_state_initial();
            emit("OK");
        } else if ((strcmp(f.at[0], "BEGIN") == 0) && (f.count == 6U) && (strcmp(f.at[1], "deadline") == 0)) {
            uint64_t start;
            uint32_t in_ms;
            uint32_t ack_ms;
            if (!parse_u64(f.at[3], &start) || !parse_u32_field(f.at[4], &in_ms) ||
                !parse_u32_field(f.at[5], &ack_ms)) {
                return fail("bad BEGIN deadline: ", f.at[2]);
            }
            monitor = kd_deadline_start(start, in_ms, ack_ms);
            emit("OK");
        } else if ((strcmp(f.at[0], "INIT") == 0) && (f.count == 8U)) {
            if (!parse_state(&f.at[1], &state)) {
                return fail("INIT holds a state the implementation cannot represent", "");
            }
            emit("OK");
        } else if ((strcmp(f.at[0], "EVENT") == 0) && (f.count == 4U)) {
            kd_event_tag_t tag;
            uint32_t raw = 0U;
            char state_text[160];
            char command_text[48];
            kd_decision_t d;
            kd_event_t ev;
            if (!event_tag_from_name(f.at[2], &tag)) {
                (void)snprintf(out, sizeof out, "ERROR %s unknown event type", f.at[1]);
                emit(out);
                continue;
            }
            if (event_takes_value(tag)) {
                uint64_t wide;
                if (!parse_u64(f.at[3], &wide)) {
                    (void)snprintf(out, sizeof out, "ERROR %s missing or non-numeric value", f.at[1]);
                    emit(out);
                    continue;
                }
                if (wide > UINT32_MAX) {
                    /* Not representable in the 32-bit raw field: never truncate. */
                    (void)snprintf(out, sizeof out, "ERROR %s value does not fit the 32-bit event field", f.at[1]);
                    emit(out);
                    continue;
                }
                raw = (uint32_t)wide;
            }
            ev = make_event(tag, raw);
            d = kd_lighting_decide(&state, &ev);
            state = d.next;
            format_state(&state, state_text, sizeof state_text);
            format_command(&d.command, command_text, sizeof command_text);
            (void)snprintf(out, sizeof out, "RESULT %s %s %s %s %s", f.at[1], kd_decision_kind_name(d.kind),
                           kd_reason_name(d.reason), command_text, state_text);
            emit(out);
        } else if ((strcmp(f.at[0], "NOTIFY") == 0) && (f.count == 8U)) {
            uint64_t t_ms;
            kd_notify_t n;
            kd_deadline_monitor_t next;
            if (!parse_notify(f.at, &t_ms, &n)) {
                return fail("bad NOTIFY ", f.at[1]);
            }
            if (kd_deadline_notify(&monitor, t_ms, &n, &next) != KD_DEADLINE_OK) {
                return fail("deadline monitor rejected NOTIFY ", f.at[1]);
            }
            monitor = next;
            (void)snprintf(out, sizeof out, "OK %s", f.at[1]);
            emit(out);
        } else if ((strcmp(f.at[0], "TICK") == 0) && (f.count == 3U)) {
            uint64_t t_ms;
            kd_deadline_monitor_t next;
            kd_generated_t g;
            if (!parse_u64(f.at[2], &t_ms)) {
                return fail("bad TICK ", f.at[1]);
            }
            if (kd_deadline_tick(&monitor, t_ms, &next, &g) != KD_DEADLINE_OK) {
                return fail("deadline monitor rejected TICK ", f.at[1]);
            }
            monitor = next;
            (void)snprintf(out, sizeof out, "GENERATED %s %" PRIu32, f.at[1], g.count);
            for (uint32_t i = 0U; i < g.count; ++i) {
                const size_t used = strlen(out);
                if (g.events[i].tag == KD_EVENT_ACK_TIMEOUT) {
                    (void)snprintf(out + used, sizeof out - used, " ACK_TIMEOUT %u", (unsigned)g.events[i].id.value);
                } else {
                    (void)snprintf(out + used, sizeof out - used, " INPUT_TIMEOUT -");
                }
            }
            emit(out);
        } else if ((strcmp(f.at[0], "END") == 0) && (f.count == 1U)) {
            return 0;
        } else {
            return fail("unexpected line: ", f.at[0]);
        }
    }
    return 0;
}

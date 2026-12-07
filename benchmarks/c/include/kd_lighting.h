/*
 * Baseline A (Issue E05-02): cabin ambient lighting decision function in C11.
 *
 * Specification: docs/requirements/lighting.md (v1, E06-01) and
 * docs/requirements/lighting-transitions.csv (rows T-001..T-069).
 * Requirement IDs: LGT-001..LGT-005, EXP-01.
 *
 * Design rules of this baseline (benchmarks/c/README.md):
 *   - The decision function is pure: no I/O, no clock, no global or static
 *     mutable state, no dynamic memory. Input is read through const pointers,
 *     the result is returned by value.
 *   - The requested mode is a tagged union (enum tag + union payload). Each
 *     tag has exactly one meaningful payload (LGT-001).
 *   - Range-restricted values (brightness, lux, command ID) are wrapped in
 *     single-member structs so that a raw integer cannot be passed where a
 *     checked value is expected (compile-fail tests in tests/compile_fail/).
 *     Values are only created through the kd_*_from_raw constructors, which
 *     reject out-of-range input instead of clamping or wrapping (LGT-002).
 *   - Fixed-width integer types only.
 *
 * This is a research example. It is not a production or safety-related
 * component and makes no claim of conformance to any coding standard.
 */
#ifndef KD_LIGHTING_H
#define KD_LIGHTING_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ---- Numeric limits (lighting.md section 5.2) ---------------------------- */

#define KD_BRIGHTNESS_MAX       100U
#define KD_LUX_MAX              100000U
#define KD_COMMAND_ID_MIN       1U
#define KD_COMMAND_ID_MAX       65535U
#define KD_AUTO_BRIGHTNESS_MIN  20U
#define KD_AUTO_BRIGHTNESS_SPAN 60U
#define KD_AUTO_LUX_KNEE        1000U

/* ---- Checked value types ------------------------------------------------- */

/* Brightness in percent, 0..100. 0 means off. */
typedef struct {
    uint8_t percent;
} kd_brightness_t;

/* Ambient light sample in lux, 0..100000. */
typedef struct {
    uint32_t lux;
} kd_lux_t;

/* Command ID, 1..65535. 0 is never used as an ID. */
typedef struct {
    uint16_t value;
} kd_command_id_t;

/* Return true and store the value only when raw is within 0..100. */
bool kd_brightness_from_raw(uint32_t raw, kd_brightness_t *out);
/* Return true and store the value only when raw is within 0..100000. */
bool kd_lux_from_raw(uint32_t raw, kd_lux_t *out);
/* Return true and store the value only when raw is within 1..65535. */
bool kd_command_id_from_raw(uint32_t raw, kd_command_id_t *out);

/* Automatic brightness: 20 + floor(60 * min(lux, 1000) / 1000), 20..80. */
kd_brightness_t kd_auto_brightness(kd_lux_t lux);

/* ---- Requested mode (tagged union, LGT-001) ------------------------------ */

typedef enum {
    KD_MODE_OFF = 0,
    KD_MODE_MANUAL = 1,
    KD_MODE_AUTO = 2,
    KD_MODE_FAULT = 3,
} kd_mode_tag_t;

typedef enum {
    KD_FAULT_ACTUATOR_FAILED = 0,
    KD_FAULT_ACTUATOR_NO_RESPONSE = 1,
} kd_fault_reason_t;

typedef struct {
    kd_mode_tag_t tag;
    union {
        kd_brightness_t manual;    /* valid when tag == KD_MODE_MANUAL */
        kd_brightness_t automatic; /* valid when tag == KD_MODE_AUTO */
        kd_fault_reason_t fault;   /* valid when tag == KD_MODE_FAULT */
    } as;
} kd_mode_t;

kd_mode_t kd_mode_off(void);
kd_mode_t kd_mode_manual(kd_brightness_t brightness);
kd_mode_t kd_mode_auto(kd_brightness_t brightness);
kd_mode_t kd_mode_fault(kd_fault_reason_t reason);

/* ---- Optional values ------------------------------------------------------ */

/* Confirmed output: unknown, or a brightness confirmed by a matching ACK_OK. */
typedef struct {
    bool known;
    kd_brightness_t value; /* meaningful only when known */
} kd_confirmed_output_t;

/* Pending command: none, or (command ID, target brightness). At most one. */
typedef struct {
    bool present;
    kd_command_id_t id;         /* meaningful only when present */
    kd_brightness_t brightness; /* meaningful only when present */
} kd_pending_t;

/* Last ambient light: not received, or the last accepted sample. */
typedef struct {
    bool received;
    kd_lux_t value; /* meaningful only when received */
} kd_last_lux_t;

/* ---- State (lighting.md section 4) ---------------------------------------- */

typedef struct {
    kd_mode_t mode;
    kd_confirmed_output_t confirmed;
    kd_pending_t pending;
    kd_last_lux_t last_lux;
    kd_command_id_t next_command_id;
} kd_state_t;

/* Initial state: OFF, confirmed unknown, no pending, no lux, next ID 1. */
kd_state_t kd_state_initial(void);

/*
 * Check every representation invariant of a state (tags in range, payloads
 * in range, IDs non-zero, a SET-sized pending brightness). States built with
 * the constructors above and returned by kd_lighting_decide always pass.
 */
bool kd_state_is_valid(const kd_state_t *state);

/* ---- Events (lighting.md section 5.1) ------------------------------------- */

typedef enum {
    KD_EVENT_REQ_OFF = 0,
    KD_EVENT_REQ_MANUAL = 1,
    KD_EVENT_REQ_AUTO = 2,
    KD_EVENT_SAMPLE = 3,
    KD_EVENT_INPUT_TIMEOUT = 4,
    KD_EVENT_ACK_OK = 5,
    KD_EVENT_ACK_FAIL = 6,
    KD_EVENT_ACK_TIMEOUT = 7,
    KD_EVENT_RESET = 8,
} kd_event_tag_t;

/*
 * An event carries the raw, unchecked value received from the input adapter
 * (lighting.md section 7.1: non-negative integers are passed on even when out
 * of range, and the decision function answers ERROR). 32 bits covers every
 * value of the golden input sequences.
 */
typedef struct {
    kd_event_tag_t tag;
    union {
        uint32_t brightness_raw; /* KD_EVENT_REQ_MANUAL */
        uint32_t lux_raw;        /* KD_EVENT_SAMPLE */
        uint32_t command_id_raw; /* KD_EVENT_ACK_OK, _ACK_FAIL, _ACK_TIMEOUT */
    } as;
} kd_event_t;

kd_event_t kd_event_req_off(void);
kd_event_t kd_event_req_manual(uint32_t brightness_raw);
kd_event_t kd_event_req_auto(void);
kd_event_t kd_event_sample(uint32_t lux_raw);
kd_event_t kd_event_input_timeout(void);
kd_event_t kd_event_ack_ok(uint32_t command_id_raw);
kd_event_t kd_event_ack_fail(uint32_t command_id_raw);
kd_event_t kd_event_ack_timeout(uint32_t command_id_raw);
kd_event_t kd_event_reset(void);

/* ---- Decision (lighting.md section 5.5) ----------------------------------- */

typedef enum {
    KD_DECISION_ACCEPTED = 0,
    KD_DECISION_SAFE_SIDE = 1,
    KD_DECISION_REJECTED = 2,
    KD_DECISION_IGNORED = 3,
    KD_DECISION_ERROR = 4,
} kd_decision_kind_t;

typedef enum {
    KD_REASON_OK = 0,
    KD_REASON_ACK_CONFIRMED,
    KD_REASON_FAULT_OFF_REQUEST,
    KD_REASON_RESET_ACCEPTED,
    KD_REASON_INPUT_TIMEOUT_SAFE_OFF,
    KD_REASON_ACTUATOR_FAILED,
    KD_REASON_ACTUATOR_NO_RESPONSE,
    KD_REASON_FAULT_OFF_FAILED,
    KD_REASON_FAULT_OFF_NO_RESPONSE,
    KD_REASON_FAULT_ACTIVE,
    KD_REASON_RECOVERY_CONDITION_NOT_MET,
    KD_REASON_NOT_IN_FAULT,
    KD_REASON_STALE_OR_DUPLICATE_ACK,
    KD_REASON_STALE_ACK_TIMEOUT,
    KD_REASON_INVALID_BRIGHTNESS,
    KD_REASON_INVALID_SAMPLE,
    KD_REASON_INVALID_COMMAND_ID,
    /*
     * Not part of specification v1. Returned (with KD_DECISION_ERROR and the
     * state unchanged) only for an event whose tag is outside kd_event_tag_t,
     * which the event constructors cannot produce. Tag validation at a
     * language boundary belongs to the C ABI (INT-03, E16-01).
     */
    KD_REASON_INVALID_EVENT_TAG,
} kd_reason_t;

typedef enum {
    KD_COMMAND_NO_CHANGE = 0,
    KD_COMMAND_SET = 1, /* id and brightness (1..100) are meaningful */
    KD_COMMAND_OFF = 2, /* id is meaningful */
} kd_command_tag_t;

typedef struct {
    kd_command_tag_t tag;
    kd_command_id_t id;
    kd_brightness_t brightness;
} kd_command_t;

typedef struct {
    kd_decision_kind_t kind;
    kd_reason_t reason;
    kd_command_t command;
    kd_state_t next;
} kd_decision_t;

/*
 * The decision function. Pure: the result depends only on *state and *event.
 * Precondition: kd_state_is_valid(state). Events built with the kd_event_*
 * constructors are always accepted; out-of-range values give KD_DECISION_ERROR.
 */
kd_decision_t kd_lighting_decide(const kd_state_t *state, const kd_event_t *event);

/* ---- Names used by the adapter and the tests ------------------------------ */

const char *kd_decision_kind_name(kd_decision_kind_t kind);
const char *kd_reason_name(kd_reason_t reason);
const char *kd_mode_tag_name(kd_mode_tag_t tag);
const char *kd_fault_reason_name(kd_fault_reason_t reason);
const char *kd_command_tag_name(kd_command_tag_t tag);
const char *kd_event_tag_name(kd_event_tag_t tag);

#ifdef __cplusplus
}
#endif

#endif /* KD_LIGHTING_H */

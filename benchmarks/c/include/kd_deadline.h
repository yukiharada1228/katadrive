/*
 * Baseline A (Issue E05-02): deadline monitor (lighting.md sections 5.4, 7.4).
 *
 * The monitor is driven by explicit times; it never reads a clock. Every
 * operation takes the previous monitor value through a const pointer and
 * writes the next value to *out, so the caller owns all state (no global or
 * static mutable state, no dynamic memory).
 *
 * The monitor does not look at the lighting state. It only receives, per
 * decided event: the kind of the event (request / sample / other), the time,
 * the decision kind, the issued command ID and, for ACK_OK / ACK_FAIL, the
 * command ID carried by the event (section 7.4).
 *
 * Requirement IDs: LGT-004.2, LGT-005.6.
 */
#ifndef KD_DEADLINE_H
#define KD_DEADLINE_H

#include <stdbool.h>
#include <stdint.h>

#include "kd_lighting.h"

#ifdef __cplusplus
extern "C" {
#endif

#define KD_INPUT_DEADLINE_MS 500U
#define KD_ACK_DEADLINE_MS   200U

/*
 * Number of response deadlines that can run at the same time. The lighting
 * control keeps at most one pending command (LGT-005.2), so one would be
 * enough when the monitor is wired to it; the extra slots keep the monitor
 * independent of that invariant. Starting a deadline when all slots are in
 * use is reported as KD_DEADLINE_ERR_CAPACITY, never silently dropped.
 */
#define KD_ACK_TIMER_SLOTS 4U
#define KD_GENERATED_MAX   (KD_ACK_TIMER_SLOTS + 1U)

typedef enum {
    KD_NOTIFY_REQUEST = 0, /* REQ_OFF, REQ_MANUAL, REQ_AUTO */
    KD_NOTIFY_SAMPLE = 1,
    KD_NOTIFY_OTHER = 2,
} kd_notify_kind_t;

typedef struct {
    bool active;
    kd_command_id_t id;
    uint64_t started_ms;
} kd_ack_timer_t;

typedef struct {
    uint32_t input_deadline_ms;
    uint32_t ack_deadline_ms;
    uint64_t now_ms;          /* last time seen (notify or tick) */
    uint64_t input_origin_ms; /* start of the running input deadline */
    bool input_timeout_generated;
    kd_ack_timer_t ack[KD_ACK_TIMER_SLOTS];
} kd_deadline_monitor_t;

typedef struct {
    kd_event_tag_t event;  /* event that was decided */
    kd_notify_kind_t kind; /* request / sample / other */
    kd_decision_kind_t decision;
    bool issued; /* a SET or OFF command was issued */
    kd_command_id_t issued_id;
    bool has_event_id;     /* ACK_OK / ACK_FAIL / ACK_TIMEOUT carried an ID */
    uint32_t event_id_raw; /* raw ID of the event (may be out of range) */
} kd_notify_t;

typedef struct {
    kd_event_tag_t tag; /* KD_EVENT_INPUT_TIMEOUT or KD_EVENT_ACK_TIMEOUT */
    kd_command_id_t id; /* meaningful for KD_EVENT_ACK_TIMEOUT */
    uint64_t due_ms;
} kd_generated_event_t;

typedef struct {
    uint32_t count;
    kd_generated_event_t events[KD_GENERATED_MAX];
} kd_generated_t;

typedef enum {
    KD_DEADLINE_OK = 0,
    KD_DEADLINE_ERR_TIME_REVERSED = 1, /* time went backwards: input error */
    KD_DEADLINE_ERR_CAPACITY = 2,      /* no free response deadline slot */
} kd_deadline_status_t;

/* Monitor started at start_ms (the first input deadline origin). */
kd_deadline_monitor_t kd_deadline_start(uint64_t start_ms, uint32_t input_deadline_ms, uint32_t ack_deadline_ms);

/*
 * Record the decision of an event processed at t_ms (section 7.4). On error
 * *out is a copy of *in.
 */
kd_deadline_status_t kd_deadline_notify(const kd_deadline_monitor_t *in, uint64_t t_ms, const kd_notify_t *notify,
                                        kd_deadline_monitor_t *out);

/*
 * Advance time to t_ms and list the expiry events generated since the last
 * call, ordered by due time (input deadline before response deadlines when
 * equal, then by slot order). Each expiry is generated once. On error *out is
 * a copy of *in and *generated is empty.
 */
kd_deadline_status_t kd_deadline_tick(const kd_deadline_monitor_t *in, uint64_t t_ms, kd_deadline_monitor_t *out,
                                      kd_generated_t *generated);

#ifdef __cplusplus
}
#endif

#endif /* KD_DEADLINE_H */

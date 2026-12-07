/*
 * Baseline A (Issue E05-02): deadline monitor (lighting.md sections 5.4, 7.4).
 */
#include "kd_deadline.h"

kd_deadline_monitor_t kd_deadline_start(uint64_t start_ms, uint32_t input_deadline_ms, uint32_t ack_deadline_ms) {
    kd_deadline_monitor_t m = {0};
    m.input_deadline_ms = input_deadline_ms;
    m.ack_deadline_ms = ack_deadline_ms;
    m.now_ms = start_ms;
    m.input_origin_ms = start_ms;
    m.input_timeout_generated = false;
    for (uint32_t i = 0U; i < KD_ACK_TIMER_SLOTS; ++i) {
        m.ack[i].active = false;
    }
    return m;
}

static bool is_response(kd_event_tag_t tag) {
    return (tag == KD_EVENT_ACK_OK) || (tag == KD_EVENT_ACK_FAIL);
}

kd_deadline_status_t kd_deadline_notify(const kd_deadline_monitor_t *in, uint64_t t_ms, const kd_notify_t *notify,
                                        kd_deadline_monitor_t *out) {
    kd_deadline_monitor_t next = *in;
    *out = *in;
    if (t_ms < in->now_ms) {
        return KD_DEADLINE_ERR_TIME_REVERSED;
    }
    next.now_ms = t_ms;

    /* Input deadline origin: a request or sample whose decision is not ERROR. */
    if (((notify->kind == KD_NOTIFY_REQUEST) || (notify->kind == KD_NOTIFY_SAMPLE)) &&
        (notify->decision != KD_DECISION_ERROR)) {
        next.input_origin_ms = t_ms;
        next.input_timeout_generated = false;
    }

    /* ACK_OK / ACK_FAIL stop the deadline of their ID, whatever the decision. */
    if (is_response(notify->event) && notify->has_event_id) {
        kd_command_id_t id;
        if (kd_command_id_from_raw(notify->event_id_raw, &id)) {
            for (uint32_t i = 0U; i < KD_ACK_TIMER_SLOTS; ++i) {
                if (next.ack[i].active && (next.ack[i].id.value == id.value)) {
                    next.ack[i].active = false;
                }
            }
        }
    }

    /* An issued command starts its response deadline. */
    if (notify->issued) {
        bool started = false;
        for (uint32_t i = 0U; (i < KD_ACK_TIMER_SLOTS) && !started; ++i) {
            if (!next.ack[i].active) {
                next.ack[i].active = true;
                next.ack[i].id = notify->issued_id;
                next.ack[i].started_ms = t_ms;
                started = true;
            }
        }
        if (!started) {
            return KD_DEADLINE_ERR_CAPACITY;
        }
    }

    *out = next;
    return KD_DEADLINE_OK;
}

static void push(kd_generated_t *g, kd_event_tag_t tag, kd_command_id_t id, uint64_t due_ms) {
    /* Insertion keeps the list ordered by due time; equal times keep push order. */
    uint32_t pos = g->count;
    while ((pos > 0U) && (g->events[pos - 1U].due_ms > due_ms)) {
        g->events[pos] = g->events[pos - 1U];
        --pos;
    }
    g->events[pos].tag = tag;
    g->events[pos].id = id;
    g->events[pos].due_ms = due_ms;
    g->count += 1U;
}

kd_deadline_status_t kd_deadline_tick(const kd_deadline_monitor_t *in, uint64_t t_ms, kd_deadline_monitor_t *out,
                                      kd_generated_t *generated) {
    kd_deadline_monitor_t next = *in;
    const kd_command_id_t no_id = {0};
    *out = *in;
    generated->count = 0U;
    if (t_ms < in->now_ms) {
        return KD_DEADLINE_ERR_TIME_REVERSED;
    }
    next.now_ms = t_ms;

    /* Elapsed times are computed by subtraction: origin <= now <= t_ms. */
    if (!next.input_timeout_generated && ((t_ms - next.input_origin_ms) >= next.input_deadline_ms)) {
        push(generated, KD_EVENT_INPUT_TIMEOUT, no_id, next.input_origin_ms + next.input_deadline_ms);
        next.input_timeout_generated = true;
    }
    for (uint32_t i = 0U; i < KD_ACK_TIMER_SLOTS; ++i) {
        if (next.ack[i].active && ((t_ms - next.ack[i].started_ms) >= next.ack_deadline_ms)) {
            push(generated, KD_EVENT_ACK_TIMEOUT, next.ack[i].id, next.ack[i].started_ms + next.ack_deadline_ms);
            next.ack[i].active = false; /* generated once */
        }
    }

    *out = next;
    return KD_DEADLINE_OK;
}

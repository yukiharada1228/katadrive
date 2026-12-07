/*
 * Numeric golden dump of baseline A (Issue E07-03; CORE-05, LGT-002).
 *
 * Calls the public API of baseline A (benchmarks/c, Issue E05-02) for the
 * numeric operations listed in docs/domain/numeric-spec.md and prints one
 * tab-separated line per input. The Rust tests of kd-lighting-domain and
 * kd-lighting-app read the output (testdata/numeric/c-baseline-a-v1.tsv)
 * and must give the same result for every line.
 *
 * Baseline A is not modified: this file only links its objects.
 *
 * Line formats (fields separated by one TAB):
 *   brightness      <raw u32>  ok <percent> | err
 *   lux             <raw u32>  ok <lux>     | err
 *   command_id      <raw u32>  ok <id>      | err
 *   auto            <lux>      <percent>
 *   command_id_next <id>       <next id>
 *   input_deadline  <origin>   <t>  ok none | ok due <due> | time_reversed
 *   ack_deadline    <start>    <t>  ok none | ok due <due> | time_reversed
 */
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

#include "kd_deadline.h"
#include "kd_lighting.h"

static void dump_brightness(uint32_t raw) {
    kd_brightness_t b;
    if (kd_brightness_from_raw(raw, &b)) {
        printf("brightness\t%" PRIu32 "\tok %u\n", raw, (unsigned)b.percent);
    } else {
        printf("brightness\t%" PRIu32 "\terr\n", raw);
    }
}

static void dump_lux(uint32_t raw) {
    kd_lux_t l;
    if (kd_lux_from_raw(raw, &l)) {
        printf("lux\t%" PRIu32 "\tok %" PRIu32 "\n", raw, l.lux);
    } else {
        printf("lux\t%" PRIu32 "\terr\n", raw);
    }
}

static void dump_command_id(uint32_t raw) {
    kd_command_id_t id;
    if (kd_command_id_from_raw(raw, &id)) {
        printf("command_id\t%" PRIu32 "\tok %u\n", raw, (unsigned)id.value);
    } else {
        printf("command_id\t%" PRIu32 "\terr\n", raw);
    }
}

static int dump_auto(uint32_t raw) {
    kd_lux_t l;
    if (!kd_lux_from_raw(raw, &l)) {
        return 1;
    }
    printf("auto\t%" PRIu32 "\t%u\n", raw, (unsigned)kd_auto_brightness(l).percent);
    return 0;
}

/*
 * The successor of a command ID is not a public function of baseline A. It is
 * observed through the decision function: from a state with no pending
 * command, confirmed output unknown and next command ID = id, REQ_MANUAL(50)
 * issues SET(id, 50) and the next state holds the successor.
 */
static int dump_command_id_next(uint32_t raw) {
    kd_state_t s = kd_state_initial();
    kd_event_t e = kd_event_req_manual(50U);
    kd_decision_t d;
    if (!kd_command_id_from_raw(raw, &s.next_command_id)) {
        return 1;
    }
    d = kd_lighting_decide(&s, &e);
    if ((d.command.tag != KD_COMMAND_SET) || (d.command.id.value != s.next_command_id.value)) {
        return 1;
    }
    printf("command_id_next\t%" PRIu32 "\t%u\n", raw, (unsigned)d.next.next_command_id.value);
    return 0;
}

static int dump_input_deadline(uint64_t origin, uint64_t t) {
    const kd_deadline_monitor_t m = kd_deadline_start(origin, KD_INPUT_DEADLINE_MS, KD_ACK_DEADLINE_MS);
    kd_deadline_monitor_t next;
    kd_generated_t g;
    const kd_deadline_status_t st = kd_deadline_tick(&m, t, &next, &g);
    if (st == KD_DEADLINE_ERR_TIME_REVERSED) {
        printf("input_deadline\t%" PRIu64 "\t%" PRIu64 "\ttime_reversed\n", origin, t);
        return 0;
    }
    if (st != KD_DEADLINE_OK) {
        return 1;
    }
    for (uint32_t i = 0U; i < g.count; ++i) {
        if (g.events[i].tag == KD_EVENT_INPUT_TIMEOUT) {
            printf("input_deadline\t%" PRIu64 "\t%" PRIu64 "\tok due %" PRIu64 "\n", origin, t, g.events[i].due_ms);
            return 0;
        }
    }
    printf("input_deadline\t%" PRIu64 "\t%" PRIu64 "\tok none\n", origin, t);
    return 0;
}

static int dump_ack_deadline(uint64_t start, uint64_t t) {
    const kd_deadline_monitor_t m = kd_deadline_start(start, KD_INPUT_DEADLINE_MS, KD_ACK_DEADLINE_MS);
    kd_deadline_monitor_t issued;
    kd_deadline_monitor_t next;
    kd_generated_t g;
    kd_notify_t n = {0};
    kd_deadline_status_t st;
    n.event = KD_EVENT_REQ_MANUAL;
    n.kind = KD_NOTIFY_REQUEST;
    n.decision = KD_DECISION_ACCEPTED;
    n.issued = true;
    n.issued_id.value = 1U;
    if (kd_deadline_notify(&m, start, &n, &issued) != KD_DEADLINE_OK) {
        return 1;
    }
    st = kd_deadline_tick(&issued, t, &next, &g);
    if (st == KD_DEADLINE_ERR_TIME_REVERSED) {
        printf("ack_deadline\t%" PRIu64 "\t%" PRIu64 "\ttime_reversed\n", start, t);
        return 0;
    }
    if (st != KD_DEADLINE_OK) {
        return 1;
    }
    for (uint32_t i = 0U; i < g.count; ++i) {
        if (g.events[i].tag == KD_EVENT_ACK_TIMEOUT) {
            printf("ack_deadline\t%" PRIu64 "\t%" PRIu64 "\tok due %" PRIu64 "\n", start, t, g.events[i].due_ms);
            return 0;
        }
    }
    printf("ack_deadline\t%" PRIu64 "\t%" PRIu64 "\tok none\n", start, t);
    return 0;
}

int main(void) {
    static const uint32_t brightness_raw[] = {0U, 1U, 99U, 100U, 101U, 254U, 255U, 256U, 257U, 65535U, 65536U, 4294967295U};
    static const uint32_t lux_raw[] = {0U, 1U, 999U, 1000U, 1001U, 65535U, 65536U, 99999U, 100000U, 100001U, 4294967295U};
    static const uint32_t command_id_raw[] = {0U, 1U, 2U, 65534U, 65535U, 65536U, 65537U, 4294967295U};
    static const uint32_t auto_extra[] = {1001U, 1999U, 2000U, 9999U, 10000U, 65535U, 65536U, 99999U, 100000U};
    static const uint32_t next_raw[] = {1U, 2U, 3U, 255U, 256U, 32767U, 32768U, 65533U, 65534U, 65535U};
    static const uint64_t max = UINT64_MAX;
    /* (origin, t) pairs around the input deadline (500 ms) */
    const uint64_t input_pairs[][2] = {
        {0U, 0U},          {0U, 1U},          {0U, 499U},          {0U, 500U},          {0U, 501U},
        {1000U, 999U},     {1000U, 1000U},    {1000U, 1499U},      {1000U, 1500U},      {1000U, 2000U},
        {max - 500U, max}, {max - 499U, max}, {max - 500U, max - 1U}, {max, max},          {max, 0U},
    };
    /* (start, t) pairs around the response deadline (200 ms) */
    const uint64_t ack_pairs[][2] = {
        {0U, 0U},          {0U, 199U},        {0U, 200U},          {0U, 201U},          {1000U, 999U},
        {1000U, 1199U},    {1000U, 1200U},    {max - 200U, max},   {max - 199U, max},   {max, max},
    };
    int rc = 0;

    printf("# Numeric golden of baseline A (benchmarks/c). Generated by scripts/domain/numeric_golden.sh.\n");
    printf("# Do not edit by hand. Spec: docs/domain/numeric-spec.md (E07-03).\n");
    for (size_t i = 0U; i < sizeof brightness_raw / sizeof brightness_raw[0]; ++i) {
        dump_brightness(brightness_raw[i]);
    }
    for (size_t i = 0U; i < sizeof lux_raw / sizeof lux_raw[0]; ++i) {
        dump_lux(lux_raw[i]);
    }
    for (size_t i = 0U; i < sizeof command_id_raw / sizeof command_id_raw[0]; ++i) {
        dump_command_id(command_id_raw[i]);
    }
    /* Every capped illuminance 0..1000, then values above the knee. */
    for (uint32_t lux = 0U; lux <= 1000U; ++lux) {
        rc |= dump_auto(lux);
    }
    for (size_t i = 0U; i < sizeof auto_extra / sizeof auto_extra[0]; ++i) {
        rc |= dump_auto(auto_extra[i]);
    }
    for (size_t i = 0U; i < sizeof next_raw / sizeof next_raw[0]; ++i) {
        rc |= dump_command_id_next(next_raw[i]);
    }
    for (size_t i = 0U; i < sizeof input_pairs / sizeof input_pairs[0]; ++i) {
        rc |= dump_input_deadline(input_pairs[i][0], input_pairs[i][1]);
    }
    for (size_t i = 0U; i < sizeof ack_pairs / sizeof ack_pairs[0]; ++i) {
        rc |= dump_ack_deadline(ack_pairs[i][0], ack_pairs[i][1]);
    }
    if (rc != 0) {
        fprintf(stderr, "dump_numeric: unexpected result from baseline A\n");
    }
    return rc;
}

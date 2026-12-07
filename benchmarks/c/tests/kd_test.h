/*
 * Minimal test helpers for baseline A (Issue E05-02). No external test
 * framework is used so that the baseline needs only a C11 compiler.
 *
 * Every test receives a context and records failures in it; there is no
 * global test state.
 */
#ifndef KD_TEST_H
#define KD_TEST_H

#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    const char *name;
    uint32_t checks;
    uint32_t failures;
} kd_test_ctx_t;

typedef void (*kd_test_fn_t)(kd_test_ctx_t *t);

/* Tier of a test, recorded as in E24-01: unit, boundary, property, compile-fail. */
typedef enum {
    KD_TIER_UNIT = 0,
    KD_TIER_BOUNDARY = 1,
    KD_TIER_PROPERTY = 2,
} kd_test_tier_t;

typedef struct {
    const char *name;
    kd_test_tier_t tier;
    const char *requirements; /* lighting.md section 8 IDs, comma separated */
    kd_test_fn_t fn;
} kd_test_case_t;

#define KD_CHECK(t, cond)                                                                                              \
    do {                                                                                                               \
        (t)->checks += 1U;                                                                                             \
        if (!(cond)) {                                                                                                 \
            (t)->failures += 1U;                                                                                       \
            (void)fprintf(stderr, "  FAIL %s:%d [%s] %s\n", __FILE__, __LINE__, (t)->name, #cond);                     \
        }                                                                                                              \
    } while (0)

#define KD_CHECK_MSG(t, cond, ...)                                                                                     \
    do {                                                                                                               \
        (t)->checks += 1U;                                                                                             \
        if (!(cond)) {                                                                                                 \
            (t)->failures += 1U;                                                                                       \
            (void)fprintf(stderr, "  FAIL %s:%d [%s] %s: ", __FILE__, __LINE__, (t)->name, #cond);                     \
            (void)fprintf(stderr, __VA_ARGS__);                                                                        \
            (void)fputc('\n', stderr);                                                                                 \
        }                                                                                                              \
    } while (0)

#endif /* KD_TEST_H */

/*
 * Self-test of the C harness build frame (Issue E04-05).
 *
 * It only checks that the host C compiler builds C11 code with the project
 * warning flags (ADR-0006 §4) and that the fixed-width types used at the
 * C ABI boundary have the expected sizes on the host. It does not test any
 * KataDrive behaviour; the C harness itself is added by E05-01 / E16-04.
 */
#include <stdint.h>
#include <stdio.h>

_Static_assert(sizeof(uint8_t) == 1, "uint8_t must be 1 byte");
_Static_assert(sizeof(uint16_t) == 2, "uint16_t must be 2 bytes");
_Static_assert(sizeof(uint32_t) == 4, "uint32_t must be 4 bytes");

static uint32_t add_u32(uint32_t a, uint32_t b) { return a + b; }

int main(void) {
    if (add_u32(UINT32_C(1), UINT32_C(2)) != UINT32_C(3)) {
        fprintf(stderr, "harness_selftest: FAILED\n");
        return 1;
    }
    printf("harness_selftest: ok (C %ld)\n", (long)__STDC_VERSION__);
    return 0;
}

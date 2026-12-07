/*
 * Negative case for scripts/check_objects.py (Issue E05-02): this file has
 * a global variable, a function-local static variable and a malloc call. The
 * object check must report all three. It is not part of the baseline.
 */
#include <stdint.h>
#include <stdlib.h>

uint32_t negative_counter;
uint32_t negative_case(void);

uint32_t negative_case(void) {
    static uint32_t calls;
    uint32_t *p = malloc(sizeof *p);
    calls += 1U;
    negative_counter += calls;
    if (p != NULL) {
        *p = negative_counter;
        free(p);
    }
    return calls;
}

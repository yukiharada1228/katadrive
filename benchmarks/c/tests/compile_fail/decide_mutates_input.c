/*
 * Compile-fail (purity of the decision function, LGT-005.1): the decision
 * function receives the state through a const pointer, so code with the same
 * signature cannot modify the caller's state in place.
 */
#include "kd_lighting.h"

void compile_fail_case(const kd_state_t *state);

void compile_fail_case(const kd_state_t *state) {
#ifdef KD_COMPILE_FAIL_CONTROL
    kd_state_t copy = *state;
    copy.confirmed.known = true;
    (void)copy;
#else
    state->confirmed.known = true; /* error: assignment of member in read-only object */
#endif
}

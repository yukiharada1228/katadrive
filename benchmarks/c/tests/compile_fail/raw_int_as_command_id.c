/*
 * Compile-fail (LGT-005.2, LGT-005.5): a command ID is not a plain integer;
 * a pending command cannot be given a raw (possibly 0) ID by assignment.
 */
#include "kd_lighting.h"

kd_state_t compile_fail_case(kd_state_t s);

kd_state_t compile_fail_case(kd_state_t s) {
#ifdef KD_COMPILE_FAIL_CONTROL
    (void)kd_command_id_from_raw(0U, &s.pending.id);
#else
    s.pending.id = 0U; /* error: incompatible types in assignment */
#endif
    return s;
}

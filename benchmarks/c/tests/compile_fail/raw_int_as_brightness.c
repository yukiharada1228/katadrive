/*
 * Compile-fail (LGT-002.1, LGT-002.2): a raw integer cannot be used where a
 * checked brightness is expected; it must go through kd_brightness_from_raw.
 */
#include "kd_lighting.h"

kd_mode_t compile_fail_case(void);

kd_mode_t compile_fail_case(void) {
#ifdef KD_COMPILE_FAIL_CONTROL
    kd_brightness_t b = {0};
    (void)kd_brightness_from_raw(101U, &b);
    return kd_mode_manual(b);
#else
    return kd_mode_manual(101U); /* error: incompatible type for argument */
#endif
}

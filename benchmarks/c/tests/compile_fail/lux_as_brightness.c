/*
 * Compile-fail (LGT-002.3, LGT-002.4): a lux value is a different type from a
 * brightness; only kd_auto_brightness converts one into the other.
 */
#include "kd_lighting.h"

kd_brightness_t compile_fail_case(kd_lux_t lux);

kd_brightness_t compile_fail_case(kd_lux_t lux) {
#ifdef KD_COMPILE_FAIL_CONTROL
    return kd_auto_brightness(lux);
#else
    kd_brightness_t b = lux; /* error: incompatible types when initializing */
    return b;
#endif
}

/*
 * Negative case for the static analysis gate (Issue E05-02): every analyzer
 * of `make analyze` must report this null pointer dereference and exit with a
 * non-zero status (`make analyze-negative`). It is not part of the baseline.
 */
#include <stddef.h>

int analyzer_negative(int flag);

int analyzer_negative(int flag) {
    const int *p = NULL;
    if (flag > 0) {
        return 0;
    }
    return *p;
}

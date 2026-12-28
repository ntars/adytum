/* Minimal C embedding example for libadytum. */
#include <stdio.h>
#include "adytum.h"

int main(void) {
    AdytumSession *s = adytum_session_new();
    char *out = NULL;
    int rc = adytum_session_eval(s, "x = 6 * 7; disp(x);", &out);
    printf("c: eval rc=%d out=%s\n", rc, out ? out : "(null)");
    adytum_string_free(out);
    char *v = adytum_session_get(s, "x");
    printf("c: x=%s\n", v ? v : "(null)");
    adytum_string_free(v);
    adytum_session_free(s);
    return rc;
}

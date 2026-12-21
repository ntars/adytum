#include <stdio.h>
#include "adytum.h"

int main(void) {
    AdytumSession *s = adytum_session_new();
    char *out = NULL;
    int rc = adytum_session_eval(s, "x = 6 * 7; disp(x);", &out);
    printf("rc=%d out=%s\n", rc, out ? out : "(null)");
    adytum_string_free(out);
    adytum_session_free(s);
    return rc;
}

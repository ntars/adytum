/* C smoke test for the Adytum C ABI: builds and runs against libadytum. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "adytum.h"

static int failures = 0;

static void check(int cond, const char *what) {
    if (!cond) {
        fprintf(stderr, "FAIL: %s\n", what);
        failures++;
    } else {
        printf("ok: %s\n", what);
    }
}

int main(void) {
    AdytumSession *s = adytum_session_new();
    check(s != NULL, "session created");
    check(adytum_version() != NULL, "version string");

    char *out = NULL;
    int rc = adytum_session_eval(s, "x = 2 + 3; disp(x);", &out);
    check(rc == 0, "eval rc 0");
    check(out != NULL && strstr(out, "5") != NULL, "console output contains 5");
    adytum_string_free(out);
    out = NULL;

    rc = adytum_session_eval(s, "y = x * 2; disp(y);", &out);
    check(rc == 0 && out != NULL && strstr(out, "10") != NULL, "workspace persists across calls");
    adytum_string_free(out);
    out = NULL;

    check(adytum_session_workspace_len(s) == 2, "two variables in workspace");

    rc = adytum_session_eval(s, "no_such_fn_capi(1)", &out);
    check(rc == 1 && out != NULL && strstr(out, "UndefinedFunction") != NULL, "error path rc 1");
    adytum_string_free(out);
    out = NULL;

    rc = adytum_session_eval(s, "try; error('myid:x', 'boom'); catch ME; disp(ME.identifier); end;", &out);
    check(rc == 0 && out != NULL && strstr(out, "myid:x") != NULL, "try/catch across C ABI");
    adytum_string_free(out);

    /* Extended API: ABI version, variable read, error-only eval, run_file. */
    check(adytum_abi_version() >= 1, "abi version");
    out = adytum_session_get(s, "x");
    check(out != NULL && strstr(out, "5") != NULL, "get x == 5");
    adytum_string_free(out);

    out = adytum_session_eval_error(s, "1 + 1;");
    check(out == NULL, "eval_error NULL on success");
    out = adytum_session_eval_error(s, "no_such_fn_capi2()");
    check(out != NULL && strstr(out, "UndefinedFunction") != NULL, "eval_error on failure");
    adytum_string_free(out);

    check(adytum_session_get(s, "does_not_exist") == NULL, "get missing == NULL");

    /* Workspace API: set / get / delete / list / clear. */
    check(adytum_session_set(s, "zz", "zz = 7") == 0, "set zz == 0");
    check(adytum_session_get(s, "zz") != NULL, "get zz after set");
    char *list_out = adytum_session_list(s);
    check(list_out != NULL && strstr(list_out, "zz") != NULL, "list contains zz");
    adytum_string_free(list_out);
    check(adytum_session_delete(s, "zz") == 0, "delete zz == 0");
    check(adytum_session_delete(s, "zz") == 1, "delete missing zz == 1");
    check(adytum_session_get(s, "zz") == NULL, "get deleted zz == NULL");
    check(adytum_session_set(s, "zz", "no_such_fn_zz()") == 1, "set bad code == 1");
    adytum_session_clear(s);
    check(adytum_session_workspace_len(s) == 0, "clear removes all variables");

    adytum_session_free(s);
    if (failures == 0) {
        printf("capi smoke: all checks passed\n");
        return 0;
    }
    fprintf(stderr, "capi smoke: %d failure(s)\n", failures);
    return 1;
}

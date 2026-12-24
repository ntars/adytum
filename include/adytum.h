/* Adytum C ABI (libadytum) — MIT licensed.
 *
 * Opaque session handle with a persistent base workspace. Strings are
 * NUL-terminated UTF-8; strings returned through out parameters must be
 * released with adytum_string_free(). */
#ifndef ADYTUM_H
#define ADYTUM_H

#include <stddef.h>

/* ABI compatibility rules (semantic versioning of ADYTUM_ABI_VERSION):
 *  - adding functions or extending opaque handles: same ABI version;
 *  - changing a signature, removing a symbol or changing struct layouts
 *    exposed to C: ABI version + 1;
 *  - AdytumSession is opaque: its layout is never part of the ABI. */
#ifdef __cplusplus
extern "C" {
#endif

typedef struct AdytumSession AdytumSession;

/* Creates a session; returns NULL on allocation failure. */
AdytumSession *adytum_session_new(void);

/* Frees a session (NULL is a no-op). */
void adytum_session_free(AdytumSession *session);

/* Evaluates code in the session's base workspace.
 * Returns 0 on success (out_text = console output, may be empty),
 *         1 on a runtime/syntax error (out_text = error message),
 *         2 on null arguments.
 * Always store the returned string in *out_text and release it with
 * adytum_string_free() when out_text was non-null. */
int adytum_session_eval(AdytumSession *session, const char *code, char **out_text);

/* Number of variables in the base workspace (0 for NULL). */
size_t adytum_session_workspace_len(const AdytumSession *session);

/* Library version string (static, do not free). */
const char *adytum_version(void);

/* ABI version of the header/implementation pair (must match the library). */
#define ADYTUM_ABI_VERSION 2
unsigned int adytum_abi_version(void);

/* Evaluates code; returns NULL on success or an error message (free with
 * adytum_string_free). */
char *adytum_session_eval_error(AdytumSession *session, const char *code);

/* Reads a workspace variable as a display string (NULL when missing). */
char *adytum_session_get(AdytumSession *session, const char *name);

/* Runs a .m file in the session: 0 ok, 1 error, 2 bad arguments. */
int adytum_session_run_file(AdytumSession *session, const char *path);

/* Sets (defines) a workspace variable by evaluating `code` in the session's
 * base workspace (e.g. code = "y = x + 1"). Returns 0 on success, 1 when
 * the code errors or does not define `name`, 2 on null arguments. */
int adytum_session_set(AdytumSession *session, const char *name, const char *code);

/* Deletes a base workspace variable by name.
 * Returns 0 when the variable existed (and was removed), 1 when it did not
 * exist, 2 on null arguments. */
int adytum_session_delete(AdytumSession *session, const char *name);

/* Lists the base workspace variable names, newline-separated.
 * Returns a heap-allocated string (release with adytum_string_free) or
 * null on null arguments. */
char *adytum_session_list(AdytumSession *session);

/* Clears the base workspace (all variables are removed). */
void adytum_session_clear(AdytumSession *session);

/* Releases a string returned by adytum_session_eval (NULL is a no-op). */
void adytum_string_free(char *text);

#ifdef __cplusplus
}
#endif

#endif /* ADYTUM_H */

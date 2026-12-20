/* Adytum C ABI (libadytum) — MIT licensed.
 *
 * Opaque session handle with a persistent base workspace. Strings are
 * NUL-terminated UTF-8; strings returned through out parameters must be
 * released with adytum_string_free(). */
#ifndef ADYTUM_H
#define ADYTUM_H

#include <stddef.h>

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

/* Releases a string returned by adytum_session_eval (NULL is a no-op). */
void adytum_string_free(char *text);

#ifdef __cplusplus
}
#endif

#endif /* ADYTUM_H */

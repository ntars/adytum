#!/usr/bin/env python3
"""Python ctypes embedding example for libadytum."""
import ctypes
import sys

lib_path = sys.argv[1] if len(sys.argv) > 1 else "target/release/libadytum.dylib"
lib = ctypes.CDLL(lib_path)
lib.adytum_session_new.restype = ctypes.c_void_p
lib.adytum_session_free.argtypes = [ctypes.c_void_p]
lib.adytum_session_eval.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.POINTER(ctypes.c_void_p)]
lib.adytum_session_get.argtypes = [ctypes.c_void_p, ctypes.c_char_p]
lib.adytum_session_get.restype = ctypes.c_void_p
lib.adytum_string_free.argtypes = [ctypes.c_void_p]

s = lib.adytum_session_new()
out = ctypes.c_void_p()
rc = lib.adytum_session_eval(s, b"x = 6 * 7; disp(x);", ctypes.byref(out))
text = ctypes.string_at(out).decode() if out.value else ""
print(f"python: eval rc={rc} out={text}")
lib.adytum_string_free(out)
v = lib.adytum_session_get(s, b"x")
val = ctypes.string_at(v).decode() if v else "(null)"
print(f"python: x={val}")
lib.adytum_string_free(v)
lib.adytum_session_free(s)
sys.exit(rc)

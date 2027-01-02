#!/usr/bin/env python3
"""Unit tests for scripts/mem_guard.py (stdlib only; independent of golden_gate).

Run: python3 scripts/test_mem_guard.py
"""
import io
import os
import signal
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mem_guard  # noqa: E402


class MemGuardTests(unittest.TestCase):
    def test_parse_args_compatibility_and_options(self):
        # Legacy positional form: <limit_mb> <command> [args...]
        cfg = mem_guard.parse_args(["1024", "./adytum", "eval", "disp(1)"])
        self.assertEqual(cfg.limit_mb, 1024.0)
        self.assertEqual(cfg.cmd, ["./adytum", "eval", "disp(1)"])
        self.assertIsNone(cfg.timeout)
        self.assertTrue(cfg.cleanup)

        # New flag form; command flags must be passed through verbatim.
        cfg = mem_guard.parse_args([
            "--limit-mb", "1024", "--timeout", "30", "--cleanup", "--poll-interval", "0.05",
            "./adytum", "eval", "--timeout", "not-a-guard-option",
        ])
        self.assertEqual(cfg.limit_mb, 1024.0)
        self.assertEqual(cfg.timeout, 30.0)
        self.assertEqual(cfg.poll_interval, 0.05)
        self.assertEqual(cfg.cmd, ["./adytum", "eval", "--timeout", "not-a-guard-option"])

        # --limit-mb=N / --timeout=N spellings.
        cfg = mem_guard.parse_args(["--limit-mb=512", "--timeout=1.5", "true"])
        self.assertEqual((cfg.limit_mb, cfg.timeout, cfg.cmd), (512.0, 1.5, ["true"]))
        with self.assertRaises(ValueError):
            mem_guard.parse_args(["--limit-mb", "0", "true"])

    def test_normal_exit_propagates_rc_and_peak_rss(self):
        err = io.StringIO()
        rc = mem_guard.main(
            ["1024", sys.executable, "-c", "print('ok')"],
            poll_interval=0.02, stream=err,
        )
        self.assertEqual(rc, 0)
        self.assertIn("elapsed", err.getvalue())
        self.assertIn("peak RSS", err.getvalue())

        err2 = io.StringIO()
        rc2 = mem_guard.main(
            ["--limit-mb", "1024", sys.executable, "-c", "import sys; sys.exit(7)"],
            poll_interval=0.02, stream=err2,
        )
        self.assertEqual(rc2, 7)
        self.assertIn("rc=7", err2.getvalue())

    def test_timeout_kills_group_returns_124_and_cleans_up(self):
        seen = []
        real_cleanup = mem_guard.cleanup_residual_adytum

        def spy_cleanup(pgid):
            seen.append(pgid)
            return real_cleanup(pgid)

        err = io.StringIO()
        rc = mem_guard.main(
            ["--limit-mb", "1024", "--timeout", "0.5", sys.executable,
             "-c", "import time; time.sleep(30)"],
            cleanup=spy_cleanup, poll_interval=0.05, stream=err,
        )
        self.assertEqual(rc, mem_guard.EXIT_TIMEOUT)
        self.assertEqual(len(seen), 1)
        out = err.getvalue()
        self.assertIn("timeout", out)
        self.assertIn("elapsed", out)
        self.assertIn("peak RSS", out)

    def test_limit_exceeded_125_and_residual_adytum_cleanup(self):
        cleaned = []
        err = io.StringIO()
        rc = mem_guard.main(
            ["--limit-mb", "1", "--timeout", "10", sys.executable, "-c", "pass"],
            rss_fn=lambda _pid: 2048 * 1024,
            cleanup=lambda pgid: cleaned.append(pgid) or [],
            poll_interval=0.01, stream=err,
        )
        self.assertEqual(rc, mem_guard.EXIT_LIMIT)
        self.assertEqual(len(cleaned), 1)
        self.assertIn("peak RSS", err.getvalue())

        # Only stray `adytum` processes inside the child's own process group die.
        pid, pgid = os.getpid(), 424242
        table = [
            (pid, 1, 1, 100, "python3", "python3 mem_guard.py 1024 target/release/adytum"),
            (5001, 424242, pgid, 100, "adytum", "/repo/target/release/adytum eval disp(1)"),
            (5002, 5001, pgid, 100, "adytum", "/repo/target/release/adytum run x.m"),
            (5003, 1, 999, 100, "adytum", "/repo/target/release/adytum eval disp(2)"),
            (5004, 424242, pgid, 100, "python3", "python3 -c import time"),
        ]
        killed = []
        found = mem_guard.cleanup_residual_adytum(
            pgid, table_fn=lambda: table,
            kill_fn=lambda p, sig: killed.append((p, sig)),
            self_pid=pid,
        )
        self.assertEqual(found, [5001, 5002])
        self.assertEqual([p for p, _ in killed], [5001, 5002])
        self.assertTrue(all(sig == signal.SIGKILL for _, sig in killed))


if __name__ == "__main__":
    unittest.main(verbosity=2)

#!/usr/bin/env python3
"""Run a command with a hard RSS ceiling, optional timeout and residual cleanup.

Usage:
    python3 scripts/mem_guard.py <limit_mb> <command> [args...]
    python3 scripts/mem_guard.py --limit-mb <mb> [--timeout <seconds>] <command> [args...]

The RSS of the command's whole process subtree is polled every 0.2 s. When the
total exceeds <limit_mb>, the process group is killed and the script exits 125.
When --timeout <seconds> is given and exceeded, the process group is killed and
the script exits 124. In every exit path (normal, limit, timeout, interrupt,
exception) leftover `adytum` processes in the child's own process group are
reaped. Actual elapsed time and peak RSS are printed to stderr on exit.
"""
import os
import signal
import subprocess
import sys
import time
from typing import Callable, Dict, List, Optional, Sequence, Tuple

POLL_INTERVAL = 0.2
EXIT_LIMIT = 125
EXIT_TIMEOUT = 124
EXIT_INTERRUPT = 130


def process_table() -> List[Tuple[int, int, int, int, str, str]]:
    """Return (pid, ppid, pgid, rss_kb, comm, args) for all visible processes."""
    try:
        out = subprocess.check_output(
            ["ps", "-axo", "pid=,ppid=,pgid=,rss=,comm=,args="],
            stderr=subprocess.DEVNULL,
        ).decode("utf-8", errors="replace")
    except Exception:
        return []
    rows = []
    for line in out.splitlines():
        parts = line.split(None, 5)
        if len(parts) < 6:
            continue
        try:
            pid, ppid, pgid, rss = (int(parts[0]), int(parts[1]), int(parts[2]), int(parts[3]))
        except ValueError:
            continue
        rows.append((pid, ppid, pgid, rss, parts[4], parts[5]))
    return rows


def rss_table() -> List[Tuple[int, int, int]]:
    """Lightweight (pid, ppid, rss_kb) snapshot for 0.2 s RSS polling."""
    try:
        out = subprocess.check_output(
            ["ps", "-axo", "pid=,ppid=,rss="],
            stderr=subprocess.DEVNULL,
        ).decode("utf-8", errors="replace")
    except Exception:
        return []
    rows = []
    for line in out.splitlines():
        parts = line.split()
        if len(parts) < 3:
            continue
        try:
            rows.append((int(parts[0]), int(parts[1]), int(parts[2])))
        except ValueError:
            continue
    return rows


def subtree_rss_kb(root: int, table=None) -> int:
    """Total RSS in KiB of root and all its descendants by PPID."""
    rows = rss_table() if table is None else table
    parent = {}
    rss = {}
    for row in rows:
        pid, ppid = row[0], row[1]
        mem = row[3] if len(row) >= 6 else row[2]
        parent[pid] = ppid
        rss[pid] = mem
    children: Dict[int, List[int]] = {}
    for pid, ppid in parent.items():
        children.setdefault(ppid, []).append(pid)
    total = 0
    stack = [root]
    seen = set()
    while stack:
        pid = stack.pop()
        if pid in seen:
            continue
        seen.add(pid)
        total += rss.get(pid, 0)
        stack.extend(children.get(pid, []))
    return total


def cleanup_residual_adytum(
    pgid: int,
    *,
    table_fn: Callable[[], List[Tuple[int, int, int, int, str, str]]] = process_table,
    kill_fn: Callable[[int, int], None] = lambda pid, sig: os.kill(pid, sig),
    self_pid: int = -1,
) -> List[int]:
    """Kill stray `adytum` processes left in the isolated child process group.

    The guarded command is launched with start_new_session=True, so every child
    and grandchild shares pgid == proc.pid. Only processes in that group whose
    command text mentions `adytum` are targeted; unrelated processes (including
    the guard itself and its parent) are never touched.
    """
    killed: List[int] = []
    for pid, _ppid, pgrp, _rss, comm, args in table_fn():
        if pgrp != pgid or pid == self_pid or pid == os.getpid():
            continue
        if "adytum" not in (comm + " " + args).lower():
            continue
        try:
            kill_fn(pid, signal.SIGKILL)
            killed.append(pid)
        except Exception:
            pass
    return killed


def kill_group(proc: subprocess.Popen) -> None:
    try:
        os.killpg(proc.pid, signal.SIGKILL)
    except Exception:
        try:
            proc.kill()
        except Exception:
            pass


class GuardConfig:
    def __init__(self, limit_mb: float, cmd: List[str], timeout: Optional[float] = None,
                 cleanup: bool = True, poll_interval: float = POLL_INTERVAL):
        self.limit_mb = limit_mb
        self.cmd = cmd
        self.timeout = timeout
        self.cleanup = cleanup
        self.poll_interval = poll_interval


def parse_args(argv: Sequence[str]) -> GuardConfig:
    """Parse guard options; everything after the first positional is the command.

    Options must precede the command so that flags belonging to the guarded
    command are never consumed by the guard. Both a positional limit and
    --limit-mb are accepted; --timeout <seconds> is optional.
    """
    limit_mb: Optional[float] = None
    timeout: Optional[float] = None
    cleanup = True
    poll_interval = POLL_INTERVAL
    idx = 0
    while idx < len(argv):
        arg = argv[idx]
        if arg == "--":
            idx += 1
            break
        if arg.startswith("--limit-mb=") or arg.startswith("--timeout=") or arg.startswith("--poll-interval="):
            key, _, value = arg.partition("=")
            try:
                num = float(value)
            except ValueError:
                raise ValueError(f"invalid value for {key}: {value}")
            if num <= 0:
                raise ValueError(f"{key} must be positive: {value}")
            if key == "--limit-mb":
                limit_mb = num
            elif key == "--timeout":
                timeout = num
            else:
                poll_interval = num
            idx += 1
            continue
        if arg in ("--limit-mb", "--timeout", "--poll-interval"):
            if idx + 1 >= len(argv):
                raise ValueError(f"{arg} requires a numeric value")
            try:
                num = float(argv[idx + 1])
            except ValueError:
                raise ValueError(f"invalid value for {arg}: {argv[idx + 1]}")
            if num <= 0:
                raise ValueError(f"{arg} must be positive: {argv[idx + 1]}")
            if arg == "--limit-mb":
                limit_mb = num
            elif arg == "--timeout":
                timeout = num
            else:
                poll_interval = num
            idx += 2
            continue
        if arg == "--cleanup":
            cleanup = True
            idx += 1
            continue
        if arg == "--no-cleanup":
            cleanup = False
            idx += 1
            continue
        break
    rest = list(argv[idx:])
    if limit_mb is None:
        if not rest:
            raise ValueError("missing <limit_mb>")
        try:
            limit_mb = float(rest[0])
        except ValueError:
            raise ValueError(f"invalid <limit_mb>: {rest[0]}")
        if limit_mb <= 0:
            raise ValueError(f"<limit_mb> must be positive: {rest[0]}")
        rest = rest[1:]
    if not rest:
        raise ValueError("missing <command>")
    return GuardConfig(limit_mb, rest, timeout, cleanup, poll_interval)


def main(
    argv: Optional[Sequence[str]] = None,
    *,
    rss_fn: Callable[[int], int] = subtree_rss_kb,
    sleep: Callable[[float], None] = time.sleep,
    now: Callable[[], float] = time.monotonic,
    cleanup: Callable[..., List[int]] = cleanup_residual_adytum,
    poll_interval: Optional[float] = None,
    stream=None,
) -> int:
    try:
        cfg = parse_args(list(sys.argv[1:] if argv is None else argv))
    except ValueError as exc:
        print(f"mem_guard: {exc}\n{__doc__.strip()}", file=stream or sys.stderr)
        return 2
    err = stream or sys.stderr
    interval = poll_interval if poll_interval is not None else cfg.poll_interval
    start = now()
    proc = subprocess.Popen(cfg.cmd, start_new_session=True)
    peak_kb = 0
    reason = "ok"
    rc = 0
    try:
        while True:
            elapsed = now() - start
            if cfg.timeout is not None and elapsed >= cfg.timeout and proc.poll() is None:
                reason = "timeout"
                print(
                    f"mem_guard: timeout {elapsed:.2f}s exceeded --timeout {cfg.timeout:g}s — "
                    f"killing process group",
                    file=err,
                )
                kill_group(proc)
                proc.wait()
                rc = EXIT_TIMEOUT
                break
            kb = max(0, rss_fn(proc.pid))
            if kb > peak_kb:
                peak_kb = kb
            exit_code = proc.poll()
            if exit_code is not None:
                rc = exit_code
                break
            if kb > cfg.limit_mb * 1024:
                reason = "limit"
                print(
                    f"mem_guard: RSS {kb // 1024} MB exceeded limit {cfg.limit_mb:g} MB — "
                    f"killing process group",
                    file=err,
                )
                kill_group(proc)
                proc.wait()
                rc = EXIT_LIMIT
                break
            wait_for = interval
            if cfg.timeout is not None:
                wait_for = min(wait_for, max(0.0, cfg.timeout - (now() - start)))
            sleep(wait_for)
    except KeyboardInterrupt:
        reason = "interrupt"
        kill_group(proc)
        proc.wait()
        rc = EXIT_INTERRUPT
    except Exception:
        reason = "exception"
        kill_group(proc)
        proc.wait()
        raise
    finally:
        if cfg.cleanup:
            cleanup(proc.pid)
        elapsed = now() - start
        print(
            f"mem_guard: {reason} rc={rc} elapsed {elapsed:.2f}s peak RSS {peak_kb // 1024} MB",
            file=err,
        )
    return rc


if __name__ == "__main__":
    sys.exit(main())

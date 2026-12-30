#!/usr/bin/env python3
"""Run a command with a hard memory ceiling.

Usage: python3 scripts/mem_guard.py <limit_mb> <command> [args...]

Monitors the RSS of the command's whole process subtree every 0.2 s. When the
total exceeds <limit_mb>, the process group is killed and the script exits with
125 (so a runaway build/test can never exhaust the machine's memory). The peak
RSS observed is printed to stderr on exit.
"""
import os
import signal
import subprocess
import sys
import time


def subtree_rss_kb(root: int) -> int:
    try:
        out = subprocess.check_output(
            ["ps", "-axo", "pid=,ppid=,rss="], text=True, stderr=subprocess.DEVNULL
        )
    except Exception:
        return 0
    parent = {}
    rss = {}
    for line in out.splitlines():
        parts = line.split()
        if len(parts) < 3:
            continue
        try:
            pid, ppid, mem = int(parts[0]), int(parts[1]), int(parts[2])
        except ValueError:
            continue
        parent[pid] = ppid
        rss[pid] = mem
    children = {}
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


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__.strip(), file=sys.stderr)
        return 2
    limit_mb = float(sys.argv[1])
    cmd = sys.argv[2:]
    proc = subprocess.Popen(cmd, start_new_session=True)
    peak_kb = 0
    try:
        while True:
            rc = proc.poll()
            if rc is not None:
                break
            kb = subtree_rss_kb(proc.pid)
            if kb > peak_kb:
                peak_kb = kb
            if kb > limit_mb * 1024:
                print(
                    f"mem_guard: RSS {kb // 1024} MB exceeded limit {limit_mb} MB — "
                    f"killing process group",
                    file=sys.stderr,
                )
                try:
                    os.killpg(proc.pid, signal.SIGKILL)
                except Exception:
                    proc.kill()
                proc.wait()
                print(f"mem_guard: peak RSS {peak_kb // 1024} MB", file=sys.stderr)
                return 125
            time.sleep(0.2)
    except KeyboardInterrupt:
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except Exception:
            proc.kill()
        return 130
    print(f"mem_guard: ok rc={proc.returncode} peak RSS {peak_kb // 1024} MB", file=sys.stderr)
    return proc.returncode


if __name__ == "__main__":
    sys.exit(main())

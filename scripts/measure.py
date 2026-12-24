"""Usage: python3 scripts/measure.py [app name] [seconds]"""

import ctypes
import json
import subprocess
import sys
import time

name = sys.argv[1] if len(sys.argv) > 1 else "DevKit"
seconds = float(sys.argv[2]) if len(sys.argv) > 2 else 30
libc = ctypes.CDLL(None)


def ps(*args):
    return subprocess.run(["/bin/ps", *args], capture_output=True, text=True).stdout


def processes():
    rows = (line.split(None, 1) for line in ps("-axo", "pid=,comm=").splitlines())
    return {int(pid): path for pid, path in rows}


def cpu_seconds(pid):
    parts = ps("-o", "time=", "-p", str(pid)).strip().replace(",", ".").split(":")
    return sum(float(part) * 60**power for power, part in enumerate(reversed(parts)))


def footprint_mb(pid):
    class Usage(ctypes.Structure):
        _fields_ = [("uuid", ctypes.c_uint8 * 16), ("values", ctypes.c_uint64 * 40)]

    usage = Usage()
    libc.proc_pid_rusage(pid, 4, ctypes.byref(usage))
    physical_footprint = 7
    return usage.values[physical_footprint] / 1024**2


running = processes()
main = next((pid for pid, path in running.items() if path.endswith(f"/{name}.app/Contents/MacOS/devkit")), None)
if main is None:
    sys.exit(f"{name} is not running")

# WebKit runs each web view in its own process, whose parent is launchd and not the app.
family = [pid for pid in running if libc.responsibility_get_pid_responsible_for_pid(pid) == main]
before = {pid: cpu_seconds(pid) for pid in family}
started = time.monotonic()
time.sleep(seconds)
elapsed = time.monotonic() - started

rows = [
    {
        "process": running[pid].rsplit("/", 1)[-1],
        "cpuPercent": round((cpu_seconds(pid) - before[pid]) / elapsed * 100, 2),
        "memoryMB": round(footprint_mb(pid), 1),
    }
    for pid in family
]
total = {key: round(sum(row[key] for row in rows), 2) for key in ("cpuPercent", "memoryMB")}
print(json.dumps({"app": name, "seconds": round(elapsed), "total": total, "processes": rows}, indent=2))

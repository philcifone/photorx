#!/usr/bin/env python3
"""Time photoRx against a big library (scripts/big-library.py).

Starts `target/release/photorx serve` on its own port with a fresh data
folder (never a real one), probes it every 100 ms with a request that reads the database
(as nearly every request does), and now and then a decision save, and
reports: how soon it
first answers, how long the first scan takes, the longest time it stops
answering after that, and how big the folder list is. Then it asks for a
full rescan and measures the same while that runs.

    scripts/bench-scan.py [LIBRARY] [--limit SECONDS]

A fast disk with a warm cache scans far quicker than a big NAS dataset (on
Phil's prod, 33 minutes against 10 seconds here), so what matters is not
the scan's length but whether photoRx keeps answering while it runs.
Standard library only.
"""

import argparse
import os
import shutil
import subprocess
import time
import urllib.request

PORT = 7982
TOKEN = "bench0123456789abcdef"
DATA = "target/bench-data"


def get(path, timeout=2.0):
    """(status, bytes, seconds) for GET path, or (None, 0, seconds)."""
    req = urllib.request.Request(f"http://127.0.0.1:{PORT}{path}", headers={"Cookie": f"photorx_token={TOKEN}"})
    t = time.monotonic()
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            body = r.read()
            return r.status, len(body), time.monotonic() - t
    except Exception:
        return None, 0, time.monotonic() - t


def patch(path, body):
    """Seconds a PATCH took, or None if it failed."""
    req = urllib.request.Request(f"http://127.0.0.1:{PORT}{path}", method="PATCH", data=body.encode(),
                                 headers={"Cookie": f"photorx_token={TOKEN}", "Content-Type": "application/json"})
    t = time.monotonic()
    try:
        urllib.request.urlopen(req, timeout=5).read()
        return time.monotonic() - t
    except Exception:
        return None


def post(path, body):
    req = urllib.request.Request(f"http://127.0.0.1:{PORT}{path}", method="POST", data=body.encode(), headers={"Content-Type": "application/json", "Cookie": f"photorx_token={TOKEN}"})
    try:
        urllib.request.urlopen(req, timeout=5).read()
    except Exception:
        pass


def watch(log, until_scans, limit, started, answering=False):
    """Probe until the log shows `until_scans` scans; return (first answer,
    longest gap, slowest answer, slowest save), in seconds. With
    `answering`, the server is known to be up already, so silence counts
    from the start. Every fifth probe also saves a decision (photo 1's
    flag), as culling during a scan does."""
    first = 0.0 if answering else None
    down_since = None
    worst_gap = 0.0
    slowest = 0.0
    slowest_save = 0.0
    n = 0
    while True:
        n += 1
        if first is not None and n % 5 == 0:
            took = patch("/api/photos/1", '{"flag": 0}')
            if took is not None:
                slowest_save = max(slowest_save, took)
        now = time.monotonic() - started
        status, _, took = get("/api/settings", timeout=1.0)
        if status == 200:
            slowest = max(slowest, took)
            if first is None:
                first = now
            if down_since is not None:
                worst_gap = max(worst_gap, now - down_since)
                down_since = None
        elif first is not None and down_since is None:
            down_since = now
        with open(log) as f:
            if f.read().count("scanned ") >= until_scans:
                if down_since is not None:
                    worst_gap = max(worst_gap, time.monotonic() - started - down_since)
                return first, worst_gap, slowest, slowest_save
        if now > limit:
            print(f"gave up after {limit} s")
            return first, worst_gap, slowest, slowest_save
        time.sleep(0.1)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("library", nargs="?", default="target/big-library")
    ap.add_argument("--limit", type=float, default=900)
    args = ap.parse_args()

    shutil.rmtree(DATA, ignore_errors=True)
    os.makedirs(DATA)
    log = os.path.join(DATA, "server.log")
    env = dict(os.environ, PHOTORX_TOKEN=TOKEN)
    with open(log, "w") as out:
        server = subprocess.Popen(
            ["target/release/photorx", "serve", "--root", args.library, "--data", DATA, "--host", "127.0.0.1", "--port", str(PORT)],
            stdout=out, stderr=subprocess.STDOUT, env=env,
        )
    try:
        started = time.monotonic()
        first, gap, slowest, save = watch(log, 1, args.limit, started)
        scan = [l.strip() for l in open(log) if "scanned " in l]
        print(f"first scan:  {scan[-1] if scan else 'not finished'}")
        print(f"  first answer after   {first:.1f} s" if first is not None else "  never answered")
        print(f"  longest silence      {gap:.1f} s (after the first answer)")
        print(f"  slowest answer       {slowest * 1000:.0f} ms")
        print(f"  slowest save         {save * 1000:.0f} ms")
        status, size, took = get("/api/folders", timeout=60)
        print(f"  folder list (top)    {size / 1e3:.1f} KB in {took * 1000:.0f} ms")

        post("/api/rescan", '{"look": "full"}')
        started = time.monotonic()
        _, gap, slowest, save = watch(log, 2, args.limit, started, answering=True)
        scan = [l.strip() for l in open(log) if "scanned " in l]
        print(f"rescan:      {scan[-1] if len(scan) > 1 else 'not finished'}")
        print(f"  longest silence      {gap:.1f} s")
        print(f"  slowest answer       {slowest * 1000:.0f} ms")
        print(f"  slowest save         {save * 1000:.0f} ms")
        print(f"data folder: {sum(os.path.getsize(os.path.join(d, f)) for d, _, fs in os.walk(DATA) for f in fs) / 1e6:.0f} MB")
    finally:
        server.terminate()
        server.wait()


if __name__ == "__main__":
    main()

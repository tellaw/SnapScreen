#!/usr/bin/env python3
"""Banc de mesure macOS du prototype P0-2 : latence et mémoire de l'overlay.

Préalable : npm run tauri build -- --bundles app
Usage     : python3 bench/measure.py [essais]

Attention : la fenêtre de sélection s'affiche à l'écran à chaque essai.
"""

import ctypes
import json
import os
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "src-tauri/target/release/bundle/macos/SnapScreen.app"
BINARY = f"{APP}/Contents/MacOS/snapscreen"
RESULTS = ROOT / "bench/results"

libc = ctypes.CDLL("/usr/lib/libSystem.B.dylib")


def pids():
    out = subprocess.run(["ps", "-axo", "pid="], capture_output=True, text=True).stdout
    return [int(p) for p in out.split()]


def footprint(pid):
    """Empreinte physique en Mo (la valeur « Mémoire » du Moniteur d'activité)."""
    buffer = (ctypes.c_uint64 * 64)()
    if libc.proc_pid_rusage(pid, 2, ctypes.byref(buffer)) != 0:
        return None
    return buffer[9] / 1e6  # ri_phys_footprint : 16 octets d'UUID puis 7 entiers


def memory(app_pid):
    """Processus de l'application et services WebKit dont elle est responsable."""
    rows = {}
    for pid in pids():
        if libc.responsibility_get_pid_responsible_for_pid(pid) != app_pid:
            continue
        name = subprocess.run(
            ["ps", "-o", "comm=", "-p", str(pid)], capture_output=True, text=True
        ).stdout.strip()
        mb = footprint(pid)
        if name and mb is not None:
            rows[f"{os.path.basename(name)} ({pid})"] = round(mb, 1)
    return rows


def app_pid():
    out = subprocess.run(["pgrep", "-f", BINARY], capture_output=True, text=True).stdout
    return int(out.split()[0]) if out else None


def run(mode, runs):
    log = RESULTS / f"{mode}.log"
    log.write_text("")
    subprocess.run(
        ["open", "-n", "--stderr", str(log),
         "--env", f"SNAPSCREEN_BENCH={runs}",
         "--env", f"SNAPSCREEN_OVERLAY={mode}", str(APP)],
        check=True,
    )
    result = {"runs": [], "memory": {}, "permission": None, "other": []}
    deadline = time.time() + 90 + runs * 15
    seen, pid = 0, None
    while time.time() < deadline:
        current = app_pid()
        if pid and current != pid and "BENCH done" not in log.read_text():
            result["other"].append("ÉCHEC : l'application a été quittée pendant la mesure")
            if current:
                os.kill(current, 9)
            return result
        pid = pid or current
        lines = log.read_text().split("\n")[:-1]
        for line in lines[seen:]:
            words = line.split(" ", 2)
            if words[0] != "BENCH":
                result["other"].append(line)
            elif words[1] == "run":
                result["runs"].append(json.loads(words[2]))
            elif words[1] == "phase" and pid:
                result["memory"][words[2]] = memory(pid)
            elif words[1] == "permission":
                result["permission"] = words[2] == "true"
            elif words[1] == "timeout":
                result["other"].append(line)
            elif words[1] == "done":
                return result
        seen = len(lines)
        time.sleep(0.2)
    # L'instance mesurée peut avoir été quittée puis relancée (changement d'autorisation).
    if current := app_pid():
        os.kill(current, 9)
    result["other"].append("ÉCHEC : le banc n'a pas terminé à temps")
    return result


def report(mode, r):
    print(f"\n=== {mode} === autorisation de capture : {r['permission']}")
    if r["runs"]:
        # Le premier essai est donné à part : il inclut les initialisations.
        for key in r["runs"][0]:
            values = [x[key] for x in r["runs"]]
            rest = values[1:] or values
            print(f"  {key:12} 1er {values[0]:7.1f}   médiane {statistics.median(rest):7.1f}"
                  f"   max {max(rest):7.1f}")
    for phase, rows in r["memory"].items():
        print(f"  mémoire {phase:12} total {sum(rows.values()):7.1f} Mo")
        for name, mb in rows.items():
            print(f"      {mb:7.1f}  {name}")
    for line in dict.fromkeys(r["other"]):
        if not line.startswith("overlay prêt"):
            print("  |", line)


if __name__ == "__main__":
    if sys.platform != "darwin":
        sys.exit("Banc de mesure prévu pour macOS uniquement.")
    if app_pid():
        sys.exit("SnapScreen tourne déjà : quittez-le avant de mesurer.")
    runs = int(sys.argv[1]) if len(sys.argv) > 1 else 10
    RESULTS.mkdir(parents=True, exist_ok=True)
    results = {}
    for mode in ("prewarm", "ondemand"):
        results[mode] = run(mode, runs)
        report(mode, results[mode])
        time.sleep(3)
    (RESULTS / "summary.json").write_text(json.dumps(results, indent=2, ensure_ascii=False))

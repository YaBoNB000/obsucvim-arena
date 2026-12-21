#!/usr/bin/env python3
"""Phase 8 per-workload VM performance and GC-allocation benchmark gate.

Three independent workloads are compiled with the public `obsucvim` CLI using
the default (all-protections-on) configuration and executed by the repo Luau
binary.  Each workload measures:

  * median wall time (ms) over >= 3 runs vs. native Luau source (`os.clock`)
  * GC bytes (`collectgarbage("count")` delta * 1024) over the same runs
  * GC bytes per 1000 executed virtual instructions (when a static profile
    probe binary is available; see below)

Gates (mirrors obsucvim_v2_implementation_plan.md Phase 8):

  workload                       latency gate   target   GC B/1k gate   target
  pure ALU (10^4 int/bit ops)    <= 15x         <= 10x   <= 512         <= 128
  mixed table/branch/call        <= 6x          -        <= 512         -
  native API dense               <= 1.5x        -        <= 256         -

Implementation notes / honesty constraints:
  * No benchmark numbers are synthesised or clamped.  Ratios and GC bytes
    printed are the raw medians returned by Luau.
  * `collectgarbage` in the repo Luau CLI only supports `count` / `collect`;
    GC bytes are therefore the net `count` increase across one execution
    (after a forced collect before the run), which includes per-run runtime
    instantiation.  All raw samples are printed alongside the medians.
  * Dynamic virtual-instruction counts are estimated from the compiler's
    static instruction profile (`OBSUCVIM_PROFILE_AUDIT`, only available in
    debug / audit-hooks binaries).  When no probe binary is available the
    column is reported as `n/a` and the GC-per-1k gate is marked `NO_VINS`
    rather than guessed.

Usage:
  python3 tests/bench_vm.py
  OBSUCVIM_BIN=/path/to/obsucvim python3 tests/bench_vm.py
  python3 tests/bench_vm.py --runs 5 --seed 42 --json /tmp/bench.json
Exit codes:
  0 = measurements completed (gate status is printed; see --strict to fail)
  2 = BLOCKED_NO_LUAU (luau binary unavailable)
  3 = CLI/setup error
"""
from __future__ import annotations

import argparse
import json
import os
import pathlib
import statistics
import subprocess
import sys
import tempfile
from typing import Any

HERE = pathlib.Path(__file__).resolve().parent
ENGINE = HERE.parent
REPO = ENGINE.parent

ITER = 10000

WORKLOADS: list[dict[str, Any]] = [
    {
        "name": "pure_alu",
        "desc": "pure ALU loop (10000 iterations: integer accumulate + bit32 mix)",
        "gate_ratio": 15.0,
        "target_ratio": 10.0,
        "gate_gc": 512.0,
        "target_gc": 128.0,
        "source": """local a = 0
for i = 1, 10000 do
  a = (a + i * 3) % 1000003
  local b = bit32.bxor(i, a)
  a = (a + b) % 1000003
end
print(a)
""",
        "empty_source": """local a = 0
for i = 1, 10000 do
end
print(a)
""",
        "plain_source": """local a = 0
print(a)
""",
    },
    {
        "name": "mixed_logic",
        "desc": "mixed workload (table read/write + branch + local function call)",
        "gate_ratio": 6.0,
        "target_ratio": 6.0,
        "gate_gc": 512.0,
        "target_gc": 512.0,
        "source": """local function f(x)
  return (x * 7) % 100003
end
local t = {}
local s = 0
for i = 1, 10000 do
  local k = i % 64 + 1
  t[k] = f(i)
  if i % 2 == 0 then
    s = s + t[k]
  else
    s = s - t[k]
  end
end
print(s)
""",
        "empty_source": """local function f(x)
  return (x * 7) % 100003
end
local t = {}
local s = 0
for i = 1, 10000 do
end
print(s)
""",
        "plain_source": """local function f(x)
  return (x * 7) % 100003
end
local t = {}
local s = 0
print(s)
""",
    },
    {
        "name": "native_api",
        "desc": "native API dense (string.format + # + math.floor per iteration)",
        "gate_ratio": 1.5,
        "target_ratio": 1.5,
        "gate_gc": 256.0,
        "target_gc": 256.0,
        "source": """local s = 0
for i = 1, 10000 do
  s = s + #(string.format("%d", i)) + math.floor(i / 3)
end
print(s)
""",
        "empty_source": """local s = 0
for i = 1, 10000 do
end
print(s)
""",
        "plain_source": """local s = 0
print(s)
""",
    },
]


def find_tools_bin() -> pathlib.Path | None:
    for cand in (
        pathlib.Path(os.environ.get("OBSUCVIM_TOOLS", "")) if os.environ.get("OBSUCVIM_TOOLS") else None,
        REPO / ".tools" / "bin",
        pathlib.Path("/home/user/tools/bin"),
    ):
        if cand and (cand / "luau").is_file() and os.access(cand / "luau", os.X_OK):
            return cand
    return None


def find_bin(env_key: str, candidates: list[pathlib.Path], fallback: str = "") -> pathlib.Path | None:
    if env_key in os.environ and pathlib.Path(os.environ[env_key]).is_file():
        return pathlib.Path(os.environ[env_key])
    for c in candidates:
        if c.is_file() and os.access(c, os.X_OK):
            return c
    if fallback:
        import shutil

        w = shutil.which(fallback)
        if w:
            return pathlib.Path(w)
    return None


def find_profile_bin() -> pathlib.Path | None:
    env = os.environ.get("OBSUCVIM_PROFILE_BIN")
    candidates: list[pathlib.Path] = []
    if env:
        candidates.append(pathlib.Path(env))
    candidates += [
        ENGINE / "target" / "debug" / "obsucvim",
        ENGINE / "target" / "audit" / "release" / "obsucvim",
    ]
    for c in candidates:
        if c.is_file() and os.access(c, os.X_OK):
            return c
    return None


def long_bracket_wrap(src: str) -> str:
    level = 0
    while ("]" + "=" * level + "]") in src:
        level += 1
    eq = "=" * level
    return f"[{eq}[\n{src}\n]{eq}]"


DRIVER_TEMPLATE = """local SRC = {src}
local RUNS = {runs}
local f, err = loadstring(SRC, "=bench")
if not f then
  print("BENCHROW\\tnan\\tnan\\tfalse\\tcompile_error:" .. tostring(err))
  return
end
for r = 1, RUNS do
  collectgarbage("collect")
  local m0 = collectgarbage("count")
  local t0 = os.clock()
  local ok, e = pcall(f)
  local t1 = os.clock()
  local m1 = collectgarbage("count")
  print("BENCHROW\\t" .. tostring((t1 - t0) * 1000) .. "\\t" .. tostring((m1 - m0) * 1024)
    .. "\\t" .. tostring(ok) .. "\\t" .. tostring(e or ""))
end
"""


def run_measured(luau: pathlib.Path, src: str, runs: int, timeout: int = 600) -> list[dict[str, Any]]:
    with tempfile.NamedTemporaryFile("w", suffix=".lua", delete=False, encoding="utf-8") as tf:
        tf.write(DRIVER_TEMPLATE.format(src=long_bracket_wrap(src), runs=runs))
        path = tf.name
    try:
        p = subprocess.run(
            [str(luau), path],
            capture_output=True,
            text=True,
            timeout=timeout,
            encoding="utf-8",
            errors="replace",
        )
    finally:
        os.unlink(path)
    rows: list[dict[str, Any]] = []
    for line in p.stdout.replace("\r\n", "\n").split("\n"):
        if not line.startswith("BENCHROW\t"):
            continue
        parts = line.split("\t")
        if len(parts) < 5:
            continue
        try:
            ms = float(parts[1])
            gc = float(parts[2])
        except ValueError:
            continue
        rows.append(
            {
                "ms": ms,
                "gc_bytes": gc,
                "ok": parts[3] == "true",
                "err": parts[4] if len(parts) > 4 else "",
            }
        )
    if not rows:
        raise RuntimeError(
            f"luau benchmark produced no rows (rc={p.returncode}): {p.stderr.strip()[:300]}"
        )
    return rows


def compile_artifact(obsucvim: pathlib.Path, src_path: pathlib.Path, out_path: pathlib.Path, seed: int) -> None:
    p = subprocess.run(
        [str(obsucvim), "--seed", str(seed), str(src_path), str(out_path)],
        capture_output=True,
        text=True,
        timeout=120,
    )
    if p.returncode != 0 or not out_path.is_file():
        raise RuntimeError(f"obsucvim failed on {src_path.name}: {p.stderr.strip()[:300]}")


def static_insns(probe_bin: pathlib.Path | None, src: str, seed: int) -> int | None:
    """Return compiler static VM instruction count via OBSUCVIM_PROFILE_AUDIT."""
    if probe_bin is None:
        return None
    with tempfile.TemporaryDirectory(prefix="bench_prof_") as td:
        td_p = pathlib.Path(td)
        src_p = td_p / "in.lua"
        out_p = td_p / "out.lua"
        prof_p = td_p / "prof.json"
        src_p.write_text(src, encoding="utf-8")
        env = dict(os.environ)
        env["OBSUCVIM_PROFILE_AUDIT"] = str(prof_p)
        p = subprocess.run(
            [str(probe_bin), "--seed", str(seed), str(src_p), str(out_p)],
            capture_output=True,
            text=True,
            env=env,
            timeout=120,
        )
        if p.returncode != 0 or not prof_p.is_file():
            return None
        try:
            data = json.loads(prof_p.read_text(encoding="utf-8"))
            return int(data["total_insns"])
        except Exception:
            return None


def estimate_dynamic_insns(probe_bin: pathlib.Path | None, wl: dict[str, Any], seed: int) -> int | None:
    full = static_insns(probe_bin, wl["source"], seed)
    empty = static_insns(probe_bin, wl["empty_source"], seed)
    plain = static_insns(probe_bin, wl["plain_source"], seed)
    if full is None or empty is None or plain is None:
        return None
    body = full - empty
    loopctl = empty - plain
    if body < 0 or loopctl < 0:
        return None
    # full includes the first (loopctl + body) pass; each extra iteration adds it.
    return full + (ITER - 1) * (body + loopctl)


def main() -> int:
    ap = argparse.ArgumentParser(description="Phase 8 VM benchmark gate")
    ap.add_argument("--runs", type=int, default=3, help="measured runs per workload (>=3)")
    ap.add_argument("--seed", type=int, default=42)
    ap.add_argument("--json", default="", help="optional JSON report path")
    ap.add_argument("--strict", action="store_true", help="exit 1 when any gate fails")
    args = ap.parse_args()
    if args.runs < 3:
        ap.error("--runs must be >= 3")

    tools = find_tools_bin()
    luau = (tools / "luau") if tools else None
    obsucvim = find_bin(
        "OBSUCVIM_BIN",
        [
            ENGINE / "target" / "release" / "obsucvim.exe",
            ENGINE / "target" / "release" / "obsucvim",
        ],
        "obsucvim",
    )
    probe = find_profile_bin()

    print("bench_vm: Phase 8 per-workload gate")
    print(f"  luau     : {luau if luau else 'UNAVAILABLE'}")
    print(f"  obsucvim : {obsucvim if obsucvim else 'UNAVAILABLE'}")
    print(f"  probe    : {probe if probe else 'UNAVAILABLE (GC/1k reported as n/a)'}")
    if luau is None or obsucvim is None or not luau.is_file():
        print("STATUS: BLOCKED_NO_LUAU")
        return 2

    report: dict[str, Any] = {
        "luau": str(luau),
        "obsucvim": str(obsucvim),
        "probe": str(probe) if probe else None,
        "seed": args.seed,
        "runs": args.runs,
        "workloads": [],
    }

    any_fail = False
    for wl in WORKLOADS:
        name = wl["name"]
        with tempfile.TemporaryDirectory(prefix=f"bench_{name}_") as td:
            td_p = pathlib.Path(td)
            src_p = td_p / "workload.lua"
            art_p = td_p / "artifact.lua"
            src_p.write_text(wl["source"], encoding="utf-8")
            native_rows = run_measured(luau, wl["source"], args.runs)
            compile_artifact(obsucvim, src_p, art_p, args.seed)
            art_src = art_p.read_text(encoding="utf-8")
            art_rows = run_measured(luau, art_src, args.runs)

        native_ok = all(r["ok"] for r in native_rows)
        art_ok = all(r["ok"] for r in art_rows)
        if not art_ok:
            first_err = next((r["err"] for r in art_rows if not r["ok"]), "")
            print(f"  [{name}] artifact execution error: {first_err[:200]}")

        native_ms = statistics.median([r["ms"] for r in native_rows])
        art_ms = statistics.median([r["ms"] for r in art_rows])
        native_gc = statistics.median([r["gc_bytes"] for r in native_rows])
        art_gc = statistics.median([r["gc_bytes"] for r in art_rows])
        ratio = (art_ms / native_ms) if native_ms > 0 else float("inf")
        vins = estimate_dynamic_insns(probe, wl, args.seed)
        gc_per_1k = (art_gc / (vins / 1000.0)) if vins and vins > 0 else None

        lat_pass = ratio <= wl["gate_ratio"]
        lat_target = ratio <= wl["target_ratio"]
        gc_pass = (gc_per_1k is not None and gc_per_1k <= wl["gate_gc"])
        gc_target = (gc_per_1k is not None and gc_per_1k <= wl["target_gc"])
        if not art_ok:
            lat_pass = False
            gc_pass = False
        if not lat_pass or (gc_per_1k is not None and not gc_pass):
            any_fail = True

        row = {
            "name": name,
            "desc": wl["desc"],
            "native_ms": round(native_ms, 4),
            "artifact_ms": round(art_ms, 4),
            "latency_ratio": round(ratio, 3) if ratio != float("inf") else None,
            "gate_ratio": wl["gate_ratio"],
            "target_ratio": wl["target_ratio"],
            "latency_gate": "PASS" if lat_pass else "FAIL",
            "latency_target": "MET" if lat_target else "MISSED",
            "native_gc_bytes": round(native_gc, 1),
            "artifact_gc_bytes": round(art_gc, 1),
            "vins": vins,
            "gc_bytes_per_1k_vins": round(gc_per_1k, 2) if gc_per_1k is not None else None,
            "gate_gc_per_1k": wl["gate_gc"],
            "target_gc_per_1k": wl["target_gc"],
            "gc_gate": ("NO_VINS" if gc_per_1k is None else ("PASS" if gc_pass else "FAIL")),
            "gc_target": ("NO_VINS" if gc_per_1k is None else ("MET" if gc_target else "MISSED")),
            "native_samples_ms": [round(r["ms"], 4) for r in native_rows],
            "artifact_samples_ms": [round(r["ms"], 4) for r in art_rows],
            "artifact_samples_gc_bytes": [round(r["gc_bytes"], 1) for r in art_rows],
            "artifact_ok": art_ok,
        }
        report["workloads"].append(row)

        print("-" * 78)
        print(f"[{name}] {wl['desc']}")
        print(
            f"  time : native={native_ms:.4f}ms  vm={art_ms:.4f}ms  ratio={ratio:.2f}x "
            f"(gate <= {wl['gate_ratio']}x: {row['latency_gate']}; target <= {wl['target_ratio']}x: {row['latency_target']})"
        )
        print(
            f"  gc   : native={native_gc:.1f}B  vm={art_gc:.1f}B  vins={vins if vins is not None else 'n/a'} "
            f"B/1k={row['gc_bytes_per_1k_vins'] if row['gc_bytes_per_1k_vins'] is not None else 'n/a'} "
            f"(gate <= {wl['gate_gc']}B: {row['gc_gate']}; target <= {wl['target_gc']}B: {row['gc_target']})"
        )
        print(f"  samples ms={row['artifact_samples_ms']} gc={row['artifact_samples_gc_bytes']}")

    report["any_gate_fail"] = any_fail
    if args.json:
        pathlib.Path(args.json).write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        print(f"json written: {args.json}")
    print("=" * 78)
    print("GATE:", "FAIL" if any_fail else "PASS")
    if args.strict and any_fail:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

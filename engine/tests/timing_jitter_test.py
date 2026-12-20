#!/usr/bin/env python3
"""Phase 7: slow-sandbox timing-guard jitter resistance regression.

The v15 timing guard samples `os.clock()` every 128 dispatch steps. Real
Roblox/sandbox clients see GC incremental steps, frame drops and loading
stalls as large transient spikes; the historical strict policy (two
consecutive windows above 100x baseline + 0.25s floor) poisoned the frame
lane and could surface as a silent nil-call/random crash.

Acceptance contract exercised here (requires a working Luau interpreter):

  * default `soft` mode over >= 200 normal executions with randomized
    clock offsets/jitter (bursts of at most 2 slow windows):
      - crash rate == 0%
      - anomaly/false-positive rate <= 1%
      - all outputs equal the plain-Lua reference
  * sustained stable slowdown (simulated debugger single-step stall: every
    sample after the fast baseline is slow) is still detected by `soft` via
    a deterministic, explicit bounded error (never a silent nil-call).
  * `off` and `warn` do not disturb normal execution under the same
    sustained slowdown (warn records only through audit-hooks).

Without a usable Linux Luau binary the runtime portion is honestly reported
as `BLOCKED_NO_LUAU` (no fabricated PASS).
"""
from __future__ import annotations

import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent  # engine/
REPO = ROOT.parent

BIN = Path(os.environ.get("OBSUCVIM_BIN", str(ROOT / "target" / "release" / "obsucvim")))
if not BIN.is_file():
    alt = ROOT / "target" / "debug" / "obsucvim"
    if alt.is_file():
        BIN = alt

LUAU_CANDIDATES = []
if os.environ.get("LUAU_BIN"):
    LUAU_CANDIDATES.append(Path(os.environ["LUAU_BIN"]))
LUAU_CANDIDATES.extend([
    REPO / ".tools" / "bin" / "luau",
    Path("/home/user/tools/bin/luau"),
])


def find_luau() -> Path | None:
    for cand in LUAU_CANDIDATES:
        if not str(cand):
            continue
        if not cand.is_file() or not os.access(cand, os.X_OK):
            continue
        try:
            head = cand.open("rb").read(4)
        except OSError:
            continue
        # Reject Windows PE files (e.g. MZ) that cannot execute natively on Linux.
        if head.startswith(b"\x7fELF") or head.startswith(b"#!"):
            return cand
        if head in (b"\xcf\xfa\xed\xfe", b"\xce\xfa\xed\xfe", b"\xca\xfe\xba\xbe"):
            return cand
    return None


PROGRAM = r"""
local acc = 0
local s = 0
for i = 1, 400 do
  if i % 3 == 0 then
    acc = (acc + i * 2) % 1000003
  elseif i % 3 == 1 then
    acc = (acc - i + 1000003) % 1000003
  else
    acc = (acc + 7) % 1000003
  end
  s = (s * 31 + acc + i) % 9973
end
_TJ_A = acc
_TJ_B = s
"""


def expected_outputs() -> tuple[int, int]:
    acc = 0
    s = 0
    for i in range(1, 401):
        if i % 3 == 0:
            acc = (acc + i * 2) % 1000003
        elif i % 3 == 1:
            acc = (acc - i + 1000003) % 1000003
        else:
            acc = (acc + 7) % 1000003
        s = (s * 31 + acc + i) % 9973
    return acc, s


EXP_A, EXP_B = expected_outputs()


def long_str(s: str) -> str:
    for lvl in range(1, 32):
        eq = "=" * lvl
        if f"]{eq}]" not in s:
            return f"[{eq}[\n{s}]{eq}]"
    raise RuntimeError("cannot wrap artifact in long bracket")


def compile_artifact(td: Path, mode: str | None, seed: int = 4242) -> str:
    src = td / f"src_{mode or 'default'}.lua"
    out = td / f"art_{mode or 'default'}.lua"
    src.write_text(PROGRAM, encoding="utf-8")
    cmd = [
        str(BIN), "--preset", "v15", "--dialect", "luau", "--seed", str(seed),
    ]
    if mode is not None:
        cmd.extend(["--timing-mode", mode])
    cmd.extend([str(src), str(out)])
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=180)
    if proc.returncode != 0:
        raise SystemExit(
            f"compiler failed for mode={mode}: {proc.stderr[:400]}"
        )
    return out.read_text(encoding="utf-8")


DRIVER_TMPL = r"""
local ART = __ART__
local REAL_G = getfenv(0)
local REAL_LOADSTRING = REAL_G.loadstring
local REAL_SETFENV = REAL_G.setfenv
local ENV = {}
for k, v in pairs(REAL_G) do ENV[k] = v end
ENV._G = ENV
local os_copy = {}
for k, v in pairs(REAL_G.os) do os_copy[k] = v end
local state = { n = 0, t = 0, r = 1, phase = 0, burst = 1, mode = __MODE__ }
local function lcg()
  state.r = (state.r * 1103515245 + 12345) % 2147483648
  return state.r / 2147483648
end
local function fake_clock()
  state.n = state.n + 1
  local dt
  if state.n <= 12 then
    dt = 0.0005 + lcg() * 0.0005
  elseif state.mode == "sustained" then
    dt = 0.32 + lcg() * 0.08
  else
    local m = (state.n - 12 + state.phase) % 5
    if m < state.burst then
      dt = 0.30 + lcg() * 0.08
    else
      dt = 0.0005 + lcg() * 0.0015
    end
  end
  state.t = state.t + dt
  return state.t
end
os_copy.clock = fake_clock
ENV.os = os_copy
local chunk = assert(REAL_LOADSTRING(ART, "=tj_probe"))
REAL_SETFENV(chunk, ENV)
local runs = __RUNS__
local crashes = 0
local wrong = 0
local first_err = ""
for run = 1, runs do
  state.n = 0
  state.t = 0
  state.r = 12345 + run * 7919
  state.phase = run % 5
  state.burst = 1 + (run % 2)
  ENV._TJ_A = nil
  ENV._TJ_B = nil
  local ok, err = pcall(chunk)
  if not ok then
    crashes = crashes + 1
    if first_err == "" then first_err = tostring(err) end
  elseif ENV._TJ_A ~= __EXP_A__ or ENV._TJ_B ~= __EXP_B__ then
    wrong = wrong + 1
  end
end
print("TJITTER_RESULT", crashes, wrong, runs, first_err)
"""


def run_driver(td: Path, art: str, mode: str, runs: int, tag: str) -> dict:
    lua = (
        DRIVER_TMPL.replace("__ART__", long_str(art))
        .replace("__MODE__", f'"{mode}"')
        .replace("__RUNS__", str(runs))
        .replace("__EXP_A__", str(EXP_A))
        .replace("__EXP_B__", str(EXP_B))
    )
    path = td / f"driver_{tag}.lua"
    path.write_text(lua, encoding="utf-8")
    proc = subprocess.run(
        [str(LUAU), str(path)], capture_output=True, text=True,
        errors="replace", timeout=600,
    )
    if proc.returncode != 0:
        raise SystemExit(
            f"luau driver failed ({tag}): rc={proc.returncode} stderr={proc.stderr[:400]}"
        )
    for line in proc.stdout.splitlines():
        if line.startswith("TJITTER_RESULT"):
            parts = line.split(" ", 4)
            return {
                "crashes": int(parts[1]),
                "wrong": int(parts[2]),
                "runs": int(parts[3]),
                "error": parts[4] if len(parts) > 4 else "",
            }
    raise SystemExit(f"missing TJITTER_RESULT from driver ({tag}): {proc.stdout[:300]}")


def main() -> int:
    global LUAU
    if not BIN.is_file():
        print(f"[FAIL] missing obsucvim binary: {BIN}")
        return 1
    luau = find_luau()
    if luau is None:
        tried = ", ".join(str(c) for c in LUAU_CANDIDATES if str(c))
        print(
            "BLOCKED_NO_LUAU: no usable Linux Luau executable "
            f"(tried: {tried}); runtime jitter assertions not executed"
        )
        return 0
    LUAU = luau
    print(f"binary: {BIN}")
    print(f"luau:   {LUAU}")

    with tempfile.TemporaryDirectory(prefix="obsucvim-timing-jitter-") as td_s:
        td = Path(td_s)
        default_art = compile_artifact(td, None)  # must default to soft
        soft_art = compile_artifact(td, "soft")
        off_art = compile_artifact(td, "off")
        warn_art = compile_artifact(td, "warn")

        # 1. >= 200 normal executions with transient jitter (max burst 2)
        res = run_driver(td, default_art, "jitter", 200, "default_jitter")
        crash_rate = res["crashes"] / res["runs"]
        false_pos = (res["crashes"] + res["wrong"]) / res["runs"]
        print(
            f"default soft jitter: crashes={res['crashes']}/{res['runs']} "
            f"wrong={res['wrong']} crash_rate={crash_rate:.3%} "
            f"false_positive_rate={false_pos:.3%}"
        )
        if res["runs"] < 200 or crash_rate != 0.0 or false_pos > 0.01:
            print(f"[FAIL] soft jitter acceptance violated: {res}")
            return 1

        # 2. Sustained stable slowdown (debugger single-step stall) must be
        #    identified by soft via deterministic bounded failure.
        sus_soft = run_driver(td, soft_art, "sustained", 6, "soft_sustained")
        print(
            f"soft sustained: crashes={sus_soft['crashes']}/{sus_soft['runs']} "
            f"first_err={sus_soft['error']!r}"
        )
        if sus_soft["crashes"] != sus_soft["runs"]:
            print(f"[FAIL] soft did not deterministically detect sustained slowdown: {sus_soft}")
            return 1
        err_l = sus_soft["error"].lower()
        if "nil" in err_l and ("attempt to call" in err_l or "attempt to index" in err_l):
            print(f"[FAIL] soft triggered a contextless nil-call: {sus_soft['error']!r}")
            return 1

        # 3. off / warn must not disturb execution under sustained slowdown.
        for mode, art in (("off", off_art), ("warn", warn_art)):
            r = run_driver(td, art, "sustained", 4, f"{mode}_sustained")
            print(f"{mode} sustained: crashes={r['crashes']}/{r['runs']} wrong={r['wrong']}")
            if r["crashes"] != 0 or r["wrong"] != 0:
                print(f"[FAIL] {mode} mode interfered with normal execution: {r}")
                return 1

    print("timing_jitter_test: PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())

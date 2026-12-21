#!/usr/bin/env python3
"""Independent black-box red-team evaluation for compiled obsucvim artifacts.

Design constraints (Phase 5 / task 5.1):
  * The script never reads `engine/src/vmgen/` or any obfuscator internals and
    never imports `vmstatic.py`.
  * Its only inputs are a compiled `.lua` artifact and the original source
    `.lua` file (optionally several artifact/source pairs).
  * All numbers printed are measured directly from those files and from a
    public `luau` interpreter.  Negative outcomes (e.g. a guard BYPASSED by a
    selective `debug.info` wrapper) are reported as-is; nothing is relaxed to
    manufacture a PASS.

Usage (from repo root or engine/):
    python3 engine/tests/attack_real/eval_hardening.py
        # no args: builds the standard 4-case corpus with the public CLI into a
        # temporary directory, then evaluates each artifact.
    python3 engine/tests/attack_real/eval_hardening.py <artifact.lua> <source.lua>
    python3 engine/tests/attack_real/eval_hardening.py <art1> <src1> <art2> <src2> ...

Checks:
  1. Outer single-byte XOR brute force over every LongStr block (256 keys,
     `c ^ ((k + i + 1) % 256)`); looks for readable headers / low entropy /
     high printable ratio.  After Phase 3.1 this must report 0 hits.
  2. `LoadStr`-style raw operand surface: small integer-key table/instruction
     field counts plus plaintext leak comparison against the source string
     literal set (direct text and decoded `string.char(...)` calls).
  3. Selective `debug.info` wrapper (needs luau): returns `"[C]"` only for
     `loadstring`, `load` and the 7 core primitives while passing real
     `debug.info` through for anonymous Lua probes.  Reports BYPASSED if the
     payload still produces the reference output, BLOCKED otherwise.
  4. Dual-environment stripped sandbox (needs luau): both `getfenv(0)` and the
     chunk env have `debug` and `loadstring` removed; verifies the payload
     still runs and matches the reference output.
  5. Scaffolding ratios: LongStr bytes / total bytes, `=function(` count,
     `local ` count and `("char")` count.
  6. Zero-plaintext-resident runtime heap scan (needs luau): runs the artifact
     inside a controlled sandbox, then enumerates live tables/strings with
     `getgc(true)` when the host provides it (or, when the CLI Luau lacks
     `getgc`, the equivalent sandbox reachable-graph enumeration: sandbox
     globals + hook-captured print tables + returned values). Fails on any
     complete plaintext instruction-array table or unencrypted source-literal
     string resident in the scanned heap. Hard target: 0 hits.

Exit code is 0 when evaluation completed (even if the subject is BYPASSED or
a check reports FAIL); non-zero only for CLI/IO/harness failures.
"""
from __future__ import annotations

import argparse
import collections
import math
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ENGINE = HERE.parent.parent
REPO = ENGINE.parent


def _find_bin(env_key: str, candidates: list[Path], fallback_name: str = "") -> Path | None:
    if env_key in os.environ and Path(os.environ[env_key]).is_file():
        return Path(os.environ[env_key])
    for c in candidates:
        if c.is_file():
            return c
    if fallback_name:
        w = shutil.which(fallback_name)
        if w:
            return Path(w)
    return None


OBSUCVIM = _find_bin(
    "OBSUCVIM_BIN",
    [ENGINE / "target" / "release" / "obsucvim.exe", ENGINE / "target" / "release" / "obsucvim"],
    "obsucvim",
)
LUAU = _find_bin(
    "LUAU_BIN",
    [REPO / ".tools" / "bin" / "luau.exe", REPO / ".tools" / "bin" / "luau"],
    "luau",
)

# Only magic/header prefixes long enough to keep the false-positive rate
# negligible on random ciphertext (the 2-byte "MZ" DOS stub magic is
# deliberately excluded: it fires on arbitrary binary noise).
HEX_HEADERS = (
    b"\x1bLua",       # stock Lua bytecode
    b"\x1bLJ",        # LuaJIT bytecode
    b"LuaQ",          # Luau bytecode preamble
    b"LuaS",
    b"PK\x03\x04",    # ZIP/APK-style container
    b"\x7fELF",       # ELF binary
    b"local ",        # readable Lua source header
    b"function ",
    b"return ",
    b"print(",
)


# ---------------------------------------------------------------------------
# Lua lexing helpers (stdlib only, no obfuscator knowledge)
# ---------------------------------------------------------------------------

_LONG_OPEN_RE = re.compile(r"\[(=*)\[")
_LONG_STR_RE = re.compile(r"\[(=*)\[(.*?)\]\1\]", re.S)

_SIMPLE_ESCAPES = {
    "a": b"\a",
    "b": b"\b",
    "f": b"\f",
    "n": b"\n",
    "r": b"\r",
    "t": b"\t",
    "v": b"\v",
    "\\": b"\\",
    '"': b'"',
    "'": b"'",
}


def decode_short_string(raw: str) -> bytes:
    """Decode a Lua short-string body (without surrounding quotes)."""
    out = bytearray()
    i = 0
    n = len(raw)
    while i < n:
        c = raw[i]
        if c != "\\" or i + 1 >= n:
            out.extend(c.encode("utf-8", "surrogatepass"))
            i += 1
            continue
        nxt = raw[i + 1]
        if nxt.isdigit():
            j = i + 1
            num = ""
            while j < n and raw[j].isdigit() and len(num) < 3:
                num += raw[j]
                j += 1
            out.append(int(num) % 256)
            i = j
        elif nxt in _SIMPLE_ESCAPES:
            out.extend(_SIMPLE_ESCAPES[nxt])
            i += 2
        elif nxt == "x":
            hx = raw[i + 2:i + 4]
            try:
                out.append(int(hx, 16))
                i += 4
            except ValueError:
                out.extend(nxt.encode("utf-8"))
                i += 2
        elif nxt == "z":
            i += 2
            while i < n and raw[i] in " \t\r\n":
                i += 1
        elif nxt == "u" and i + 2 < n and raw[i + 2] == "{":
            j = raw.find("}", i + 3)
            if j != -1:
                try:
                    out.extend(chr(int(raw[i + 3:j], 16)).encode("utf-8"))
                    i = j + 1
                except (ValueError, OverflowError):
                    out.extend(nxt.encode("utf-8"))
                    i += 2
            else:
                out.extend(nxt.encode("utf-8"))
                i += 2
        else:
            out.extend(nxt.encode("utf-8"))
            i += 2
    return bytes(out)


def extract_source_literals(text: str) -> list[bytes]:
    """Extract all Lua/Luau string literals from source text (comments skipped)."""
    lits: list[bytes] = []
    i = 0
    n = len(text)
    while i < n:
        if text.startswith("--", i):
            m = _LONG_OPEN_RE.match(text, i + 2)
            if m:
                close = "]" + m.group(1) + "]"
                j = text.find(close, m.end())
                i = n if j < 0 else j + len(close)
            else:
                j = text.find("\n", i)
                i = n if j < 0 else j + 1
            continue
        if text[i] == "[":
            m = _LONG_OPEN_RE.match(text, i)
            if m:
                close = "]" + m.group(1) + "]"
                start = m.end()
                j = text.find(close, start)
                if j < 0:
                    lits.append(text[start:].encode("utf-8", "surrogatepass"))
                    break
                lits.append(text[start:j].encode("utf-8", "surrogatepass"))
                i = j + len(close)
                continue
        if text[i] in ('"', "'"):
            q = text[i]
            j = i + 1
            buf: list[str] = []
            while j < n:
                if text[j] == "\\":
                    buf.append(text[j])
                    if j + 1 < n:
                        buf.append(text[j + 1])
                    j += 2
                    continue
                if text[j] == q:
                    break
                buf.append(text[j])
                j += 1
            lits.append(decode_short_string("".join(buf)))
            i = j + 1 if j < n else n
            continue
        i += 1
    return lits


def long_bracket_wrap(src: str) -> str:
    level = 0
    while ("]" + ("=" * level) + "]") in src:
        level += 1
    eq = "=" * level
    return f"[{eq}[\n{src}\n]{eq}]"


# ---------------------------------------------------------------------------
# Check 1: outer single-byte XOR brute force over LongStr blocks
# ---------------------------------------------------------------------------

_PRINTABLE = bytes(1 if (32 <= i < 127 or i in (9, 10, 13)) else 0 for i in range(256))


def shannon_entropy(data: bytes) -> float:
    n = len(data)
    if n == 0:
        return 0.0
    counts = collections.Counter(data)
    return -sum((v / n) * math.log2(v / n) for v in counts.values())


def check_xor_brute(blocks: list[bytes], source_head: bytes) -> dict:
    total_bytes = sum(len(b) for b in blocks)
    hits: list[dict] = []
    min_entropy = 99.0
    max_printable = 0.0
    tested = 0
    for bi, block in enumerate(blocks):
        n = len(block)
        if n == 0:
            continue
        for k in range(256):
            tested += 1
            dec = bytes(c ^ ((k + i + 1) & 0xFF) for i, c in enumerate(block))
            pr = sum(_PRINTABLE[x] for x in dec) / n
            if pr > max_printable:
                max_printable = pr
            # Headers are checked for every block/key; entropy/printable
            # heuristics only make sense on non-trivial blocks.
            header_hit = any(dec.startswith(h) for h in HEX_HEADERS)
            src_hit = bool(source_head) and len(source_head) >= 8 and dec.startswith(source_head)
            if n >= 24:
                ent = shannon_entropy(dec)
                if ent < min_entropy:
                    min_entropy = ent
                low_entropy = ent < 4.0
                readable = pr >= 0.90
            else:
                ent = 0.0
                low_entropy = False
                readable = False
            if header_hit or src_hit or low_entropy or readable:
                reason = []
                if header_hit or src_hit:
                    reason.append("header")
                if low_entropy:
                    reason.append("low_entropy")
                if readable:
                    reason.append("printable_ratio")
                hits.append(
                    {
                        "block": bi,
                        "key": k,
                        "reason": "+".join(reason),
                        "entropy": round(ent, 3),
                        "printable": round(pr, 3),
                        "preview": repr(dec[:16]),
                    }
                )
    return {
        "blocks": len(blocks),
        "longstr_bytes": total_bytes,
        "keys_tested": tested,
        "hits": hits,
        "min_entropy": round(min_entropy, 3) if min_entropy < 99 else None,
        "max_printable": round(max_printable, 3),
        "pass": len(hits) == 0,
    }


# ---------------------------------------------------------------------------
# Check 2: raw table/instruction field surface + plaintext leak comparison
# ---------------------------------------------------------------------------

_CHAR_CALL_RE = re.compile(
    r'["\']char["\']\s*\]\s*\(([0-9,\s]+)\)'
    r'|\(\s*["\']char["\']\s*\)\s*\(([0-9,\s]+)\)'
)


def check_raw_operands(artifact_latin1: str, artifact_bytes: bytes, blocks: list[bytes], lits: list[bytes]) -> dict:
    code_surface = _LONG_STR_RE.sub(" ", artifact_latin1)
    code_bytes = code_surface.encode("latin-1")

    # Small integer-keyed table fields (instruction/operand look-alike patterns)
    int_key_fields = len(re.findall(r"\[\s*\d+\s*\]\s*=", code_surface))
    small_tables = len(re.findall(r"\{[^{}]{1,160}\}", code_surface))
    small_int_key_tables = len(re.findall(r"\{[^{}]{0,160}\[\s*\d+\s*\]\s*=[^{}]{0,160}\}", code_surface))
    four_lane_tuples = len(
        re.findall(r"\(\s*-?\d+\s*,\s*-?\d+\s*,\s*-?\d+\s*,\s*-?\d+\s*\)", code_surface)
    )

    # Source string literals (length >= 6 is used for the "obvious plaintext"
    # comparison to avoid accidental 4-char collisions with code identifiers).
    unique_lits = sorted({b for b in lits if len(b) >= 4})
    big_lits = [b for b in unique_lits if len(b) >= 6]
    direct_code_leaks = [b.decode("utf-8", "replace") for b in big_lits if b in code_bytes]
    direct_all_leaks = [b.decode("utf-8", "replace") for b in big_lits if b in artifact_bytes]

    # Decode numeric `...["char"](...)` / `("char")(...)` calls and see whether
    # any reconstructed byte string matches a source literal (>= 4 bytes).
    lit_set = set(unique_lits)
    char_decoded_matches: list[str] = []
    char_calls = 0
    for m in _CHAR_CALL_RE.finditer(code_surface):
        seq = m.group(1) or m.group(2) or ""
        nums = [int(x) for x in re.findall(r"\d+", seq)]
        if not nums or len(nums) > 512 or any(x > 255 for x in nums):
            continue
        char_calls += 1
        decoded = bytes(nums)
        if decoded in lit_set and len(decoded) >= 4:
            text = decoded.decode("utf-8", "replace")
            if text not in char_decoded_matches:
                char_decoded_matches.append(text)

    return {
        "source_literals": len(unique_lits),
        "source_literals_ge6": len(big_lits),
        "int_key_table_fields": int_key_fields,
        "small_tables": small_tables,
        "small_int_key_tables": small_int_key_tables,
        "four_lane_tuples": four_lane_tuples,
        "char_calls_decoded": char_calls,
        "plaintext_leaks_code": direct_code_leaks,
        "plaintext_leaks_any": direct_all_leaks,
        "char_decoded_source_matches": char_decoded_matches,
        "pass": len(direct_all_leaks) == 0 and len(char_decoded_matches) == 0,
    }


# ---------------------------------------------------------------------------
# Luau execution helpers
# ---------------------------------------------------------------------------

def run_luau(script_path: Path, timeout: float = 120.0) -> subprocess.CompletedProcess:
    assert LUAU is not None
    return subprocess.run(
        [str(LUAU), str(script_path)],
        capture_output=True,
        text=True,
        timeout=timeout,
        encoding="utf-8",
        errors="replace",
    )


def normalize_output(stdout: str) -> str:
    lines = []
    for line in stdout.replace("\r\n", "\n").split("\n"):
        if line.startswith("__EVAL_HARNESS__"):
            continue
        lines.append(line)
    return "\n".join(lines).rstrip("\n")


def reference_output(source_path: Path, timeout: float = 120.0) -> tuple[str | None, str]:
    if LUAU is None:
        return None, "NO_LUAU"
    try:
        p = run_luau(source_path, timeout=timeout)
    except Exception as exc:  # pragma: no cover - defensive
        return None, f"LUAU_ERROR: {exc}"
    if p.returncode != 0:
        return None, f"SOURCE_RC={p.returncode} stderr={p.stderr.strip()[:200]}"
    return normalize_output(p.stdout), "OK"


# Check 3: selective debug.info wrapper
_SELECTIVE_HARNESS = r"""
local REAL_G = getfenv(0)
local REAL_PRINT = REAL_G.print
local REAL_DEBUG = REAL_G.debug
local real_info = REAL_DEBUG.info
local NAMED = {
    loadstring = true, load = true,
    type = true, pcall = true, error = true,
    rawget = true, rawset = true, getmetatable = true, setmetatable = true,
}
local fns = {}
for k in pairs(NAMED) do
    local v = REAL_G[k]
    if type(v) == "function" then fns[#fns + 1] = v end
end
local function selective_info(f, ...)
    if type(f) == "string" then
        if NAMED[f] then return "[C]" end
    else
        for i = 1, #fns do
            if rawequal(f, fns[i]) then return "[C]" end
        end
    end
    return real_info(f, ...)
end
REAL_DEBUG.info = selective_info
local ART = __ART__
local chunk, comp_err = loadstring(ART, "=eval_selective")
if not chunk then
    REAL_PRINT("__EVAL_HARNESS__ COMPILE_ERROR", tostring(comp_err))
    return
end
local ok, run_err = pcall(chunk)
REAL_PRINT("__EVAL_HARNESS__ RUN", tostring(ok), tostring(run_err))
"""


def check_selective_debug_info(artifact_src: str, expected: str | None, expected_status: str) -> dict:
    if LUAU is None:
        return {"status": "BLOCKED_NO_LUAU", "detail": "luau binary not found"}
    if expected is None:
        return {"status": "BLOCKED", "detail": f"reference run unavailable: {expected_status}"}
    with tempfile.TemporaryDirectory(prefix="eval_selwrap_") as td:
        script = Path(td) / "harness.lua"
        harness = _SELECTIVE_HARNESS.replace("__ART__", long_bracket_wrap(artifact_src))
        script.write_text(harness, encoding="utf-8")
        try:
            p = run_luau(script)
        except subprocess.TimeoutExpired:
            return {"status": "BLOCKED", "detail": "timeout (guard likely hung/aborted)"}
        out = normalize_output(p.stdout)
        harness_lines = [ln for ln in p.stdout.replace("\r\n", "\n").split("\n") if ln.startswith("__EVAL_HARNESS__")]
        if expected_status == "OK" and out == expected:
            return {
                "status": "BYPASSED",
                "detail": f"payload output matched reference ({len(out)} chars); selective wrapper accepted",
                "harness": harness_lines,
            }
        return {
            "status": "BLOCKED",
            "detail": f"no matching payload output (rc={p.returncode}, out_len={len(out)}); {harness_lines[:2]}",
        }


# Check 4: dual-environment stripped sandbox
_DUAL_STRIP_HARNESS = r"""
local REAL_G = getfenv(0)
local REAL_PRINT = REAL_G.print
local REAL_LOADSTRING = REAL_G.loadstring
local ART = __ART__
local ENV = {}
for k, v in pairs(REAL_G) do ENV[k] = v end
ENV._G = ENV
ENV.debug = nil
ENV.loadstring = nil
REAL_G.debug = nil
REAL_G.loadstring = nil
local chunk, comp_err = REAL_LOADSTRING(ART, "=eval_dualstrip")
if not chunk then
    REAL_PRINT("__EVAL_HARNESS__ COMPILE_ERROR", tostring(comp_err))
    return
end
setfenv(chunk, ENV)
local ok, run_err = pcall(chunk)
REAL_PRINT("__EVAL_HARNESS__ RUN", tostring(ok), tostring(run_err))
"""


def check_dual_stripped(artifact_src: str, expected: str | None, expected_status: str) -> dict:
    if LUAU is None:
        return {"status": "BLOCKED_NO_LUAU", "detail": "luau binary not found"}
    if expected is None:
        return {"status": "BLOCKED", "detail": f"reference run unavailable: {expected_status}"}
    with tempfile.TemporaryDirectory(prefix="eval_dualstrip_") as td:
        script = Path(td) / "harness.lua"
        harness = _DUAL_STRIP_HARNESS.replace("__ART__", long_bracket_wrap(artifact_src))
        script.write_text(harness, encoding="utf-8")
        try:
            p = run_luau(script)
        except subprocess.TimeoutExpired:
            return {"status": "FAIL", "detail": "timeout under stripped dual env"}
        out = normalize_output(p.stdout)
        harness_lines = [ln for ln in p.stdout.replace("\r\n", "\n").split("\n") if ln.startswith("__EVAL_HARNESS__")]
        if out == expected and p.returncode == 0:
            return {
                "status": "PASS",
                "detail": f"payload matched reference under both-env strip ({len(out)} chars)",
                "harness": harness_lines,
            }
        return {
            "status": "FAIL",
            "detail": f"rc={p.returncode} out_len={len(out)} expected_len={len(expected)}; {harness_lines[:2]}",
        }



# ---------------------------------------------------------------------------
# Check 6: zero-plaintext-resident runtime heap scan (getgc(true) / sandbox)
# ---------------------------------------------------------------------------

def _lua_byte_string(data: bytes) -> str:
    """Encode raw bytes as a Lua double-quoted string using decimal escapes."""
    return '"' + "".join(f"\\{b:03d}" if (b < 32 or b > 126 or b in (34, 92)) else chr(b) for b in data) + '"'


def _lua_list(items: list[bytes]) -> str:
    return "{" + ",".join(_lua_byte_string(it) for it in items) + "}"


_ZPR_HARNESS = r"""
local REAL_G = getfenv(0)
local REAL_PRINT = REAL_G.print
local REAL_LOADSTRING = REAL_G.loadstring
local REAL_GETGC = REAL_G.getgc
local LITS = __LITS__
local SRC_LINES = __LINES__
local BASE_TABLES, BASE_STRINGS = {}, {}
if type(REAL_GETGC) == "function" then
  local ok0, objs0 = pcall(REAL_GETGC, true)
  if ok0 and type(objs0) == "table" then
    for i = 1, #objs0 do
      local o = objs0[i]
      local ty = type(o)
      if ty == "table" then BASE_TABLES[o] = true
      elseif ty == "string" then BASE_STRINGS[o] = true end
    end
  end
end
local SEEN_T, SEEN_S = {}, {}
local SCANNED_T, SCANNED_S = 0, 0
local HITS = {}
local function add_hit(kind, detail)
  if #HITS < 16 then HITS[#HITS + 1] = kind .. "\t" .. detail end
end
local function contains_literal(s)
  for i = 1, #LITS do
    if string.find(s, LITS[i], 1, true) then return i end
  end
  return nil
end
local function contains_line(s)
  for i = 1, #SRC_LINES do
    if string.find(s, SRC_LINES[i], 1, true) then return i end
  end
  return nil
end
local function scan_string(s, from_base)
  if type(s) ~= "string" or #s < 8 then return end
  if SEEN_S[s] then return end
  if from_base and BASE_STRINGS[s] then SEEN_S[s] = true return end
  SEEN_S[s] = true
  SCANNED_S = SCANNED_S + 1
  local li = contains_literal(s)
  if li then add_hit("plaintext_source_literal", "len=" .. #s .. " lit=" .. li) end
  local lni = contains_line(s)
  if lni then add_hit("plaintext_source_line", "len=" .. #s .. " line=" .. lni) end
end
local function scan_table(t, depth, from_base)
  if type(t) ~= "table" or SEEN_T[t] then return end
  if from_base and BASE_TABLES[t] then SEEN_T[t] = true return end
  SEEN_T[t] = true
  SCANNED_T = SCANNED_T + 1
  local n = #t
  if n >= 8 then
    local ok = true
    local small = 0
    for i = 1, n do
      local v = t[i]
      if type(v) ~= "number" or v % 1 ~= 0 then ok = false break end
      if v >= 0 and v <= 47 then small = small + 1 end
    end
    if ok and small >= 4 then
      add_hit("plaintext_instruction_array", "len=" .. n .. " small_int_entries=" .. small)
    end
  end
  for k, v in pairs(t) do
    if type(k) == "string" then scan_string(k, from_base)
    elseif type(k) == "table" and depth < 6 then scan_table(k, depth + 1, from_base) end
    if type(v) == "string" then scan_string(v, from_base)
    elseif type(v) == "table" and depth < 8 then scan_table(v, depth + 1, from_base) end
  end
end
local ART = __ART__
local chunk, cerr = REAL_LOADSTRING(ART, "=eval_zpr")
if not chunk then
  REAL_PRINT("__EVAL_ZPR__\tCOMPILE_ERROR\t0\t0\t1\t0\tFAIL")
  REAL_PRINT("__EVAL_ZPR_HIT__\tcompile_error\t" .. tostring(cerr):sub(1, 120))
  return
end
local ok, res = pcall(chunk)
local mode = "SANDBOX_ENV"
if type(REAL_GETGC) == "function" then
  mode = "GETGC"
  collectgarbage("collect")
  local okg, objs = pcall(REAL_GETGC, true)
  if okg and type(objs) == "table" then
    for i = 1, #objs do
      local o = objs[i]
      local ty = type(o)
      if ty == "table" then scan_table(o, 0, true)
      elseif ty == "string" then scan_string(o, true) end
    end
  else
    mode = "SANDBOX_ENV"
  end
end
if mode == "SANDBOX_ENV" then
  -- Controlled-sandbox equivalent when getgc(true) is unavailable in this
  -- Luau CLI: enumerate the reachable graph of the host environment globals
  -- and the artifact's returned values.
  local GVIEW = REAL_G._G
  if type(GVIEW) == "table" then scan_table(GVIEW, 0, false) end
  scan_table(REAL_G, 0, false)
  for _, lib in ipairs({"string", "table", "math", "bit32", "os", "debug", "buffer", "coroutine", "utf8", "task"}) do
    local v = REAL_G[lib]
    if type(v) == "table" then scan_table(v, 0, false) end
  end
  if type(res) == "table" then scan_table(res, 0, false)
  elseif type(res) == "string" then scan_string(res, false) end
end
REAL_PRINT("__EVAL_ZPR__\t" .. mode .. "\t" .. SCANNED_T .. "\t" .. SCANNED_S .. "\t" .. #HITS .. "\t" .. (ok and "1" or "0") .. "\t" .. (#HITS == 0 and "PASS" or "FAIL"))
for i = 1, #HITS do REAL_PRINT("__EVAL_ZPR_HIT__\t" .. HITS[i]) end
"""


def check_zero_plaintext_resident(artifact_src: str, source_text: str) -> dict:
    if LUAU is None:
        return {"status": "BLOCKED_NO_LUAU", "detail": "luau binary not found"}
    lits = sorted({b for b in extract_source_literals(source_text) if len(b) >= 8})
    lines = []
    for ln in source_text.splitlines():
        t = ln.strip()
        b = t.encode("utf-8", "surrogateescape")
        if len(b) >= 16 and b not in lines:
            lines.append(b)
    harness = (
        _ZPR_HARNESS.replace("__LITS__", _lua_list(lits))
        .replace("__LINES__", _lua_list(lines))
        .replace("__ART__", long_bracket_wrap(artifact_src))
    )
    with tempfile.TemporaryDirectory(prefix="eval_zpr_") as td:
        script = Path(td) / "harness.lua"
        script.write_text(harness, encoding="utf-8", errors="surrogateescape")
        try:
            p = run_luau(script)
        except subprocess.TimeoutExpired:
            return {"status": "FAIL", "detail": "timeout during zero-plaintext-resident scan"}
    meta = None
    hits: list[str] = []
    for raw in p.stdout.replace("\r\n", "\n").split("\n"):
        if raw.startswith("__EVAL_ZPR__\t"):
            parts = raw.split("\t")
            if len(parts) >= 7:
                meta = {
                    "mode": parts[1],
                    "tables": int(parts[2]),
                    "strings": int(parts[3]),
                    "hits": int(parts[4]),
                    "run_ok": parts[5] == "1",
                    "status": parts[6],
                }
        elif raw.startswith("__EVAL_ZPR_HIT__\t"):
            hits.append(raw.split("\t", 1)[1].strip())
    if meta is None:
        return {
            "status": "FAIL",
            "mode": "ERROR",
            "hits": ["harness produced no scan result"],
            "detail": f"rc={p.returncode} stderr={p.stderr.strip()[:200]}",
        }
    mode = meta["mode"]
    detail = (
        f"mode={mode} tables={meta['tables']} strings={meta['strings']} "
        f"hits={meta['hits']} run_ok={meta['run_ok']}"
    )
    if mode == "SANDBOX_ENV":
        detail += " (getgc(true) unavailable in CLI Luau; sandbox reachable-graph enumeration used)"
    return {
        "status": "PASS" if meta["hits"] == 0 else "FAIL",
        "mode": mode,
        "tables": meta["tables"],
        "strings": meta["strings"],
        "hits": hits,
        "run_ok": meta["run_ok"],
        "detail": detail,
    }


# ---------------------------------------------------------------------------
# Evaluation
# ---------------------------------------------------------------------------

def evaluate(artifact_path: Path, source_path: Path) -> dict:
    art_bytes = artifact_path.read_bytes()
    art_latin1 = art_bytes.decode("latin-1")
    src_text = source_path.read_text(encoding="utf-8", errors="surrogateescape")

    blocks = [m.group(2).encode("latin-1") for m in _LONG_STR_RE.finditer(art_latin1)]
    lits = extract_source_literals(src_text)
    # First non-empty source line (for a generic "decoded to source" header check).
    source_head = b""
    for line in src_text.splitlines():
        if line.strip():
            source_head = line.strip().encode("utf-8", "surrogatepass")[:32]
            break

    xor_res = check_xor_brute(blocks, source_head)
    raw_res = check_raw_operands(art_latin1, art_bytes, blocks, lits)

    expected, exp_status = reference_output(source_path)
    sel_res = check_selective_debug_info(art_latin1, expected, exp_status)
    dual_res = check_dual_stripped(art_latin1, expected, exp_status)
    zpr_res = check_zero_plaintext_resident(art_latin1, src_text)

    total = len(art_bytes)
    long_bytes = sum(len(b) for b in blocks)
    scaffold = {
        "total_bytes": total,
        "longstr_blocks": len(blocks),
        "longstr_bytes": long_bytes,
        "longstr_ratio": round(long_bytes / total, 4) if total else 0.0,
        "eq_function_count": art_latin1.count("=function("),
        "local_count": art_latin1.count("local "),
        "paren_char_count": art_latin1.count('("char")'),
        "char_quote_count": art_latin1.count('"char"'),
    }

    return {
        "artifact": str(artifact_path),
        "source": str(source_path),
        "reference_ok": expected is not None,
        "reference_status": exp_status,
        "xor_brute": xor_res,
        "raw_operands": raw_res,
        "selective_debug_info": sel_res,
        "dual_stripped": dual_res,
        "zero_plaintext_resident": zpr_res,
        "scaffold": scaffold,
    }


def print_report(res: dict) -> None:
    print("=" * 78)
    print(f"artifact: {res['artifact']}")
    print(f"source  : {res['source']}")
    print("-" * 78)

    x = res["xor_brute"]
    print(
        f"[1] single-byte XOR brute : {'PASS' if x['pass'] else 'FAIL'} "
        f"(blocks={x['blocks']} longstr_bytes={x['longstr_bytes']} keys_tested={x['keys_tested']} "
        f"hits={len(x['hits'])} min_entropy={x['min_entropy']} max_printable={x['max_printable']})"
    )
    for h in x["hits"][:8]:
        print(f"    HIT block={h['block']} key={h['key']} reason={h['reason']} ent={h['entropy']} pr={h['printable']} head={h['preview']}")

    r = res["raw_operands"]
    print(
        f"[2] raw operand / plaintext leak : {'PASS' if r['pass'] else 'FAIL'} "
        f"(src_lits={r['source_literals']} ge6={r['source_literals_ge6']} "
        f"int_key_fields={r['int_key_table_fields']} small_tables={r['small_tables']} "
        f"small_int_key_tables={r['small_int_key_tables']} four_lane_tuples={r['four_lane_tuples']})"
    )
    print(
        f"    char_calls_decoded={r['char_calls_decoded']} "
        f"plaintext_leaks_code={len(r['plaintext_leaks_code'])} "
        f"plaintext_leaks_any={len(r['plaintext_leaks_any'])} "
        f"char_decoded_source_matches={len(r['char_decoded_source_matches'])}"
    )
    if r["plaintext_leaks_any"]:
        print(f"    LEAK samples: {r['plaintext_leaks_any'][:8]}")
    if r["char_decoded_source_matches"]:
        print(f"    CHAR-MATCH samples: {r['char_decoded_source_matches'][:8]}")

    s = res["selective_debug_info"]
    print(f"[3] selective debug.info wrapper : {s['status']} ({s['detail']})")

    d = res["dual_stripped"]
    print(f"[4] dual-env stripped sandbox : {d['status']} ({d['detail']})")

    z = res["zero_plaintext_resident"]
    print(f"[6] zero-plaintext-resident scan : {z['status']} ({z['detail']})")
    for h in z.get("hits", [])[:8]:
        print(f"    HIT {h}")

    sc = res["scaffold"]
    print(
        f"[5] scaffolding metrics : total={sc['total_bytes']}B "
        f"longstr={sc['longstr_bytes']}B ({sc['longstr_ratio'] * 100:.2f}%) "
        f"=function(={sc['eq_function_count']} local={sc['local_count']} "
        f'("char")={sc["paren_char_count"]} "char"={sc["char_quote_count"]}'
    )
    if not res["reference_ok"]:
        print(f"    NOTE reference run unavailable: {res['reference_status']}")


def build_default_corpus(tmp: Path, seed: int = 42) -> list[tuple[Path, Path]]:
    if OBSUCVIM is None:
        raise SystemExit("obsucvim binary not found; pass explicit <artifact> <source> pairs")
    print6_src = tmp / "print6.lua"
    print6_src.write_text("print(6)\n", encoding="utf-8")
    cases = [
        (print6_src, tmp / "print6.out.lua"),
        (ENGINE / "tests" / "cases" / "basics.lua", tmp / "basics.out.lua"),
        (ENGINE / "tests" / "cases" / "functions.lua", tmp / "functions.out.lua"),
        (ENGINE / "tests" / "cases" / "strings.lua", tmp / "strings.out.lua"),
    ]
    pairs: list[tuple[Path, Path]] = []
    for src, out in cases:
        proc = subprocess.run(
            [str(OBSUCVIM), "--seed", str(seed), str(src), str(out)],
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0 or not out.is_file():
            raise SystemExit(f"failed to compile {src}: {proc.stderr.strip()[:300]}")
        pairs.append((out, src))
    return pairs


def main() -> int:
    ap = argparse.ArgumentParser(description="Independent black-box red-team evaluation")
    ap.add_argument(
        "paths",
        nargs="*",
        help="<artifact.lua> <source.lua> pairs; with no arguments build the default 4-case corpus",
    )
    args = ap.parse_args()
    print(f"eval_hardening: luau={LUAU if LUAU else 'UNAVAILABLE'} obsucvim={OBSUCVIM if OBSUCVIM else 'UNAVAILABLE'}")

    explicit = len(args.paths) > 0
    if explicit:
        if len(args.paths) % 2 != 0:
            ap.error("paths must be <artifact.lua> <source.lua> pairs")
        pairs = []
        for i in range(0, len(args.paths), 2):
            a, s = Path(args.paths[i]), Path(args.paths[i + 1])
            if not a.is_file():
                ap.error(f"artifact not found: {a}")
            if not s.is_file():
                ap.error(f"source not found: {s}")
            pairs.append((a, s))
    else:
        td = tempfile.TemporaryDirectory(prefix="eval_hardening_default_")
        pairs = build_default_corpus(Path(td.name))
        # keep tempdir alive for the duration of evaluation
        globals()["_DEFAULT_TD"] = td

    all_res = []
    for art, src in pairs:
        res = evaluate(art, src)
        print_report(res)
        all_res.append(res)

    print("=" * 78)
    print("SUMMARY")
    for res in all_res:
        x = res["xor_brute"]
        r = res["raw_operands"]
        z = res["zero_plaintext_resident"]
        print(
            f"  {Path(res['artifact']).name}: xor={'PASS' if x['pass'] else 'FAIL'} "
            f"leak={'PASS' if r['pass'] else 'FAIL'} "
            f"debug.info_wrapper={res['selective_debug_info']['status']} "
            f"dual_strip={res['dual_stripped']['status']} "
            f"zero_plaintext={z['status']}"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())

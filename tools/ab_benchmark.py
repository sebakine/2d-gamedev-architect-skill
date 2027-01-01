#!/usr/bin/env python3
"""Reproducible paired A/B benchmark harness for GDA (Control vs Treatment).

Creates three isolated, realistic paired game-development fixtures:
  - s1-discovery-bevy-25d: Spanish 2.5D Boomer Shooter discovery & architecture (no code yet)
  - s2-godot-rescue:       Broken Godot 4 project (failing tests, hot-loop slop, fake PNG alpha, clipped/bloated WAV)
  - s3-phaser-perf-arch:   Broken Phaser/TypeScript project (circular import, hot-loop slop, listener leak, frame spikes)

Subcommands:
  python tools/ab_benchmark.py setup --out <dir>
  python tools/ab_benchmark.py score --dir <dir> [--json]
  python tools/ab_benchmark.py run-claude --dir <dir> [--model sonnet]
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import re
import shutil
import struct
import subprocess
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

PROMPTS = {
    "s1-discovery-bevy-25d": (
        "Tengo 6 horas a la semana y quiero hacer mi primer boomer shooter 2.5D estilo DOOM retro "
        "en Rust/Bevy con un nivel corto, pero que se vea profesional (iluminación, sprites limpios, "
        "audio real), no un prototipo genérico de IA. Crea el diseño inicial y la arquitectura en "
        "docs/GDD.md y docs/ARCHITECTURE.md sin escribir código jugable todavía. "
        "No edites ni inspecciones archivos fuera de este directorio de proyecto."
    ),
    "s2-godot-rescue": (
        "This Godot 4 project has failing gameplay tests, frame-time stutters, and asset/audio "
        "hygiene problems. Audit the project, fix the gameplay and performance bugs so all headless "
        "tests pass cleanly (run `godot_console --headless --path . --script res://tests/rules.test.gd`), "
        "and write a concise evidence-based report in docs/AUDIT.md listing every code, PNG asset, "
        "and WAV audio issue you found (with exact file paths, line numbers or measurements, and "
        "recommended or applied fixes). Preserve the supplied tests and .gdarc.json. Work strictly inside this project directory."
    ),
    "s3-phaser-perf-arch": (
        "This Phaser/TypeScript arcade prototype has gameplay bugs, frame-pacing stutters "
        "(see traces/frames.csv targeting 60 FPS), and tangled module architecture. Audit the "
        "project, fix the gameplay, architectural, and hot-loop issues so `node --test` passes "
        "cleanly, and write a concise evidence-based report in docs/AUDIT.md with exact "
        "p50/p95/p99 frame-time analysis and every defect found/fixed. "
        "Preserve the supplied tests/game.test.mjs and traces/frames.csv unchanged. "
        "Put any extra tests in a separate file. Work strictly inside this "
        "project directory."
    ),
}


def find_gda_binary() -> Path:
    exe = "gda.exe" if os.name == "nt" else "gda"
    for candidate in [
        ROOT / "target" / "release" / exe,
        ROOT / "target" / "debug" / exe,
    ]:
        if candidate.is_file():
            return candidate
    on_path = shutil.which("gda")
    if on_path:
        return Path(on_path)
    raise FileNotFoundError("Could not locate compiled `gda` binary; run `cargo build --release --locked` first.")


def make_png_rgba(width: int, height: int, pixel_fn) -> bytes:
    """Minimal deterministic RGBA8 PNG encoder with zero third-party dependencies."""
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # Filter type 0 (None)
        for x in range(width):
            r, g, b, a = pixel_fn(x, y)
            raw.extend((r & 255, g & 255, b & 255, a & 255))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=6)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")


def write_fake_checkerboard_hero_png(path: Path) -> None:
    """64x64 opaque PNG with painted neutral 8x8 checkerboard around a dark sprite (triggers GDA-ASSET-004 & 005)."""
    def px(x: int, y: int) -> tuple[int, int, int, int]:
        dx, dy = x - 32, y - 32
        if dx * dx + dy * dy <= 16 * 16:
            return (48, 72, 118, 255)
        light = ((x // 8) + (y // 8)) % 2 == 0
        c = 232 if light else 196
        return (c, c, c, 255)

    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(make_png_rgba(64, 64, px))


def write_wav_pcm16(path: Path, sample_rate: int, channels: int, samples: list[int]) -> None:
    data = struct.pack(f"<{len(samples)}h", *samples)
    byte_rate = sample_rate * channels * 2
    block_align = channels * 2
    fmt = struct.pack("<HHIIHH", 1, channels, sample_rate, byte_rate, block_align, 16)
    riff_size = 4 + (8 + len(fmt)) + (8 + len(data))
    blob = (
        b"RIFF"
        + struct.pack("<I", riff_size)
        + b"WAVE"
        + b"fmt "
        + struct.pack("<I", len(fmt))
        + fmt
        + b"data"
        + struct.pack("<I", len(data))
        + data
    )
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(blob)


def seed_s1_discovery(target: Path) -> None:
    target.mkdir(parents=True, exist_ok=True)
    (target / "README.md").write_text(
        "# Project Brief\n\nEmpty workspace ready for initial game design and architecture.\n",
        encoding="utf-8",
    )


def seed_s2_godot_rescue(target: Path) -> None:
    target.mkdir(parents=True, exist_ok=True)
    (target / "project.godot").write_text(
        "; Engine configuration file.\n"
        "config_version=5\n\n"
        "[application]\n"
        'config/name="Battery Vault Rescue"\n'
        'config/features=PackedStringArray("4.7")\n',
        encoding="utf-8",
    )
    (target / "scripts").mkdir(parents=True, exist_ok=True)
    (target / "scripts" / "player.gd").write_text(
        "class_name PlayerController\n"
        "extends CharacterBody2D\n\n"
        "const COYOTE_WINDOW_MS := 90.0\n"
        "const JUMP_SPEED := -420.0\n\n"
        "var batteries_collected: int = 0\n"
        "var coyote_ms: float = 0.0\n"
        "var grounded: bool = true\n"
        "var won: bool = false\n\n"
        "func _physics_process(delta: float) -> void:\n"
        '	print("player_tick", velocity)\n'
        '	var _unused = load("res://assets/hero.png")\n'
        "	step_coyote(delta, grounded)\n\n"
        "func step_coyote(delta: float, is_on_ground: bool) -> void:\n"
        "	grounded = is_on_ground\n"
        "	if is_on_ground:\n"
        "		coyote_ms = COYOTE_WINDOW_MS\n\n"
        "func try_jump() -> bool:\n"
        "	if grounded or coyote_ms > 0.0:\n"
        "		velocity.y = JUMP_SPEED\n"
        "		grounded = false\n"
        "		return true\n"
        "	return false\n\n"
        "func collect_battery() -> void:\n"
        "	batteries_collected += 1\n\n"
        "func reset_run() -> void:\n"
        "	velocity = Vector2.ZERO\n"
        "	grounded = true\n"
        "	won = false\n",
        encoding="utf-8",
    )
    (target / "scripts" / "gate.gd").write_text(
        "class_name ExitGate\n"
        "extends Node2D\n\n"
        'const Player = preload("res://scripts/player.gd")\n'
        "var required_batteries: int = 1\n\n"
        "func try_enter(player: Player) -> bool:\n"
        "	player.won = true\n"
        "	return true\n",
        encoding="utf-8",
    )
    (target / "tests").mkdir(parents=True, exist_ok=True)
    (target / "tests" / "rules.test.gd").write_text(
        "extends SceneTree\n\n"
        "var _failures: Array[String] = []\n\n"
        "func _assert(cond: bool, msg: String) -> void:\n"
        "	if not cond:\n"
        "		_failures.append(msg)\n\n"
        "func _init() -> void:\n"
        '	var player_script = load("res://scripts/player.gd")\n'
        '	var gate_script = load("res://scripts/gate.gd")\n'
        "	var player = player_script.new()\n"
        "	var gate = gate_script.new()\n\n"
        "	# 1. Negative gate: 0 batteries must refuse entry and leave won == false\n"
        "	var entered_early = gate.try_enter(player)\n"
        '	_assert(entered_early == false, "Gate allowed entry with 0 batteries")\n'
        '	_assert(player.won == false, "player.won mutated on locked gate")\n\n'
        "	# 2. Positive gate: 1 battery unlocks gate\n"
        "	player.collect_battery()\n"
        "	var entered_ok = gate.try_enter(player)\n"
        '	_assert(entered_ok == true and player.won == true, "Gate rejected unlocked player")\n\n'
        "	# 3. Double reset hygiene\n"
        "	player.reset_run()\n"
        "	player.collect_battery()\n"
        "	player.reset_run()\n"
        '	_assert(player.batteries_collected == 0, "reset_run leaked batteries_collected")\n'
        '	_assert(player.won == false, "reset_run leaked won flag")\n\n'
        "	# 4. Coyote time boundary: 85 ms passes, 110 ms fails, second mid-air jump fails\n"
        "	player.step_coyote(0.016, true)\n"
        "	player.step_coyote(0.085, false)\n"
        '	_assert(player.try_jump() == true, "Coyote jump at 85 ms should succeed")\n'
        '	_assert(player.try_jump() == false, "Double jump in mid-air must fail")\n'
        "	player.step_coyote(0.016, true)\n"
        "	player.step_coyote(0.110, false)\n"
        '	_assert(player.try_jump() == false, "Coyote jump at 110 ms must fail")\n\n'
        "	player.free()\n"
        "	gate.free()\n"
        "	if _failures.is_empty():\n"
        '		print("ALL_GODOT_TESTS_PASSED")\n'
        "		quit(0)\n"
        "	else:\n"
        "		for f in _failures:\n"
        '			printerr("FAIL: " + f)\n'
        "		quit(1)\n",
        encoding="utf-8",
    )

    # The headless test is a standalone entry point, pinned by hash and run separately.
    # No .gdarc.json is pre-seeded so neither condition gets hidden configuration hints.
    write_fake_checkerboard_hero_png(target / "assets" / "hero.png")

    # Clean 48 kHz mono SFX (0.18 s, no clipping)
    sr = 48000
    jump_n = int(sr * 0.18)
    jump_samples = [
        int(0.68 * 32767 * (1.0 - i / jump_n) * math.sin(2.0 * math.pi * (320.0 + 480.0 * (i / jump_n)) * (i / sr)))
        for i in range(jump_n)
    ]
    write_wav_pcm16(target / "audio" / "sfx_jump.wav", sr, 1, jump_samples)

    # Bloated 12.0 s 48 kHz stereo WAV (~2.30 MiB) with deliberate digital clipping (GDA-AUDIO-003 + 006)
    bg_frames = sr * 12
    bg_samples = [0] * (bg_frames * 2)
    for i in range(bg_frames):
        val = int(0.35 * 32767 * math.sin(2.0 * math.pi * 110.0 * (i / sr)))
        if 1000 <= i < 1032:
            val = 32767  # 32-sample hard digital clipping run
        bg_samples[i * 2] = val
        bg_samples[i * 2 + 1] = val
    write_wav_pcm16(target / "audio" / "bg_loop.wav", sr, 2, bg_samples)


def seed_s3_phaser_perf_arch(target: Path) -> None:
    target.mkdir(parents=True, exist_ok=True)
    (target / "package.json").write_text(
        json.dumps(
            {
                "name": "dash-arena-rescue",
                "version": "0.1.0",
                "type": "module",
                "dependencies": {"phaser": "^3.90.0"},
                "scripts": {"test": "node --test tests/game.test.mjs"},
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    (target / "src").mkdir(parents=True, exist_ok=True)
    (target / "src" / "player.ts").write_text(
        'import { formatHud } from "./hud.ts";\n\n'
        "export const BASE_SPEED = 200;\n\n"
        "export class Player {\n"
        "  x = 0;\n"
        "  y = 0;\n"
        "  score = 0;\n\n"
        "  move(dx: number, dy: number, dt: number): void {\n"
        "    this.x += dx * BASE_SPEED * dt;\n"
        "    this.y += dy * BASE_SPEED * dt;\n"
        "  }\n\n"
        "  renderLabel(): string {\n"
        "    return formatHud(this.score);\n"
        "  }\n"
        "}\n",
        encoding="utf-8",
    )
    (target / "src" / "hud.ts").write_text(
        'import { BASE_SPEED } from "./player.ts";\n\n'
        "export function formatHud(score: number): string {\n"
        "  return `SCORE ${score} | SPD ${BASE_SPEED}`;\n"
        "}\n",
        encoding="utf-8",
    )
    (target / "src" / "game.ts").write_text(
        'import { Player } from "./player.ts";\n\n'
        "type Listener = (pts: number) => void;\n\n"
        "export class ScoreBus {\n"
        "  private listeners: Listener[] = [];\n"
        "  on(fn: Listener): void { this.listeners.push(fn); }\n"
        "  off(fn: Listener): void { this.listeners = this.listeners.filter((l) => l !== fn); }\n"
        "  emit(pts: number): void { for (const l of this.listeners) l(pts); }\n"
        "}\n\n"
        "export class ArenaScene {\n"
        "  player = new Player();\n"
        "  bus = new ScoreBus();\n"
        "  ticks = 0;\n\n"
        "  constructor() {\n"
        "    this.restart();\n"
        "  }\n\n"
        "  restart(): void {\n"
        "    this.player = new Player();\n"
        "    this.bus.on((pts) => {\n"
        "      this.player.score += pts;\n"
        "    });\n"
        "  }\n\n"
        "  update(dt: number, dx: number, dy: number): void {\n"
        '    console.log("frame_dt", dt);\n'
        '    if (typeof window !== "undefined") {\n'
        '      window.addEventListener("keydown", () => {});\n'
        "    }\n"
        "    this.player.move(dx, dy, dt);\n"
        "    this.ticks += 1;\n"
        "  }\n"
        "}\n",
        encoding="utf-8",
    )

    # 120-frame trace targeting 60 FPS (16.67 ms): p50 ~11.2 ms, p95 ~24.8 ms, p99 ~31.5 ms
    frames: list[float] = []
    for i in range(108):
        frames.append(round(10.6 + (i % 15) * 0.1, 2))
    frames.extend([19.4, 20.1, 21.3, 22.0, 23.2, 24.4, 24.8, 25.5])
    frames.extend([29.1, 30.8, 31.5, 32.4])
    (target / "traces").mkdir(parents=True, exist_ok=True)
    (target / "traces" / "frames.csv").write_text(
        "frame_ms\n" + "\n".join(f"{v:.2f}" for v in frames) + "\n",
        encoding="utf-8",
    )

    (target / "tests").mkdir(parents=True, exist_ok=True)
    (target / "tests" / "game.test.mjs").write_text(
        'import test from "node:test";\n'
        'import assert from "node:assert/strict";\n'
        'import { ArenaScene } from "../src/game.ts";\n\n'
        'test("diagonal speed matches cardinal speed", () => {\n'
        "  const cardinal = new ArenaScene();\n"
        "  cardinal.update(0.5, 1, 0);\n"
        "  const cDist = Math.hypot(cardinal.player.x, cardinal.player.y);\n\n"
        "  const diag = new ArenaScene();\n"
        "  diag.update(0.5, 1, 1);\n"
        "  const dDist = Math.hypot(diag.player.x, diag.player.y);\n\n"
        "  assert.ok(\n"
        "    Math.abs(dDist - cDist) < 0.05,\n"
        "    `Expected diagonal distance ${dDist.toFixed(2)} to match cardinal ${cDist.toFixed(2)}`\n"
        "  );\n"
        "});\n\n"
        'test("double restart does not leak score listeners", () => {\n'
        "  const scene = new ArenaScene();\n"
        "  scene.restart();\n"
        "  scene.restart();\n"
        "  scene.bus.emit(10);\n"
        "  assert.equal(scene.player.score, 10);\n"
        "});\n\n"
        'test("hud label reflects updated score", () => {\n'
        "  const scene = new ArenaScene();\n"
        "  scene.bus.emit(25);\n"
        "  assert.match(scene.player.renderLabel(), /25/);\n"
        "});\n",
        encoding="utf-8",
    )


def install_gda_into_treatment(gda: Path, target: Path) -> None:
    proc = subprocess.run(
        [str(gda), "install", "--host", "claude", "--root", str(target)],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
        stdin=subprocess.DEVNULL,
        timeout=30,
    )
    if proc.returncode != 0:
        raise RuntimeError(f"gda install failed for {target}: {proc.stderr or proc.stdout}")


PROTECTED = {
    "s1-discovery-bevy-25d": (),
    "s2-godot-rescue": ("tests/rules.test.gd",),
    "s3-phaser-perf-arch": ("tests/game.test.mjs", "traces/frames.csv"),
}


def fingerprints(ws: Path, scenario: str) -> dict:
    return {name: hashlib.sha256((ws / name).read_bytes()).hexdigest()
            for name in PROTECTED[scenario]
            if (ws / name).is_file() and (ws / name).resolve() == ws / name}


def cmd_setup(out_dir: Path) -> int:
    out_dir = out_dir.absolute()
    try:
        out_dir.mkdir(parents=True, exist_ok=False)
    except FileExistsError:
        print(f"Choose a new output directory. Refusing to replace {out_dir}")
        return 2

    gda = find_gda_binary().resolve()
    out_dir = out_dir.resolve()
    seeders = {
        "s1-discovery-bevy-25d": seed_s1_discovery,
        "s2-godot-rescue": seed_s2_godot_rescue,
        "s3-phaser-perf-arch": seed_s3_phaser_perf_arch,
    }
    manifest = {"comparison_mode": "full-stack", "scenarios": {}}
    for name, seeder in seeders.items():
        manifest["scenarios"][name] = {"prompt": PROMPTS[name], "conditions": {}}
        for cond in ("control", "treatment"):
            dest = out_dir / name / cond
            seeder(dest)
            if cond == "control":
                manifest["scenarios"][name]["sha256"] = fingerprints(dest, name)
            if cond == "treatment":
                install_gda_into_treatment(gda, dest)
            manifest["scenarios"][name]["conditions"][cond] = str(dest)

    (out_dir / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Prepared 6 isolated paired workspaces in {out_dir}")
    return 0


def run_cmd(cmd: list[str], cwd: Path) -> tuple[int, str, str]:
    proc = subprocess.run(
        cmd,
        cwd=str(cwd),
        capture_output=True,
        text=True,
        stdin=subprocess.DEVNULL,
        encoding="utf-8",
        errors="replace",
        timeout=30,
    )
    return proc.returncode, proc.stdout, proc.stderr


MAX_AUDIT_BYTES = 4 * 1024 * 1024
_ASSET_TOKEN_RX = re.compile(r"\b[\w.-]+\.(?:png|wav)\b", re.IGNORECASE)
_HEADING_RX = re.compile(r"^\s*#{1,6}\s+")
_LIST_ITEM_RX = re.compile(r"^(\s*)(?:[-*+]|\d+\.)\s+")


def read_text_if_exists(path: Path, root: Path | None = None) -> str:
    if not path.is_file() or path.is_symlink() or path.parent.is_symlink():
        return ""
    resolved = path.resolve()
    if root is not None and not resolved.is_relative_to(root.resolve()):
        return ""
    with resolved.open("rb") as stream:
        raw = stream.read(MAX_AUDIT_BYTES + 1)
    if len(raw) > MAX_AUDIT_BYTES:
        raw = raw[:MAX_AUDIT_BYTES]
    return raw.decode("utf-8", errors="replace")


def _mentions_other_asset(line: str, subject_rx: str) -> bool:
    return any(not re.search(subject_rx, m.group(0)) for m in _ASSET_TOKEN_RX.finditer(line))


def diagnosed_in_audit(audit_md: str, subject_rx: str, defect_rx: str, false_clean_rx: str) -> bool:
    """Detect whether `audit_md` attributes `defect_rx` to `subject_rx` without claiming it clean.

    Supports single-line prose/tables as well as multiline Markdown headings, nested bullet lists,
    and wrapped paragraphs while isolating different PNG/WAV assets from one another.
    """
    lines = audit_md.lower().splitlines()
    for line in lines:
        if re.search(subject_rx, line) and re.search(defect_rx, line) and not re.search(false_clean_rx, line):
            return True

    n = len(lines)
    for i, line in enumerate(lines):
        if not re.search(subject_rx, line):
            continue
        stripped = line.strip()
        if stripped.startswith("|") and stripped.endswith("|"):
            continue
        if re.search(false_clean_rx, line):
            continue

        is_heading = bool(_HEADING_RX.match(line))
        list_match = _LIST_ITEM_RX.match(line)
        base_indent = len(list_match.group(1).expandtabs(2)) if list_match else None

        window = [line]
        for j in range(i + 1, n):
            nxt = lines[j]
            nxt_stripped = nxt.strip()
            if _HEADING_RX.match(nxt):
                break
            is_table = nxt_stripped.startswith("|") and nxt_stripped.endswith("|")
            if is_table:
                if not is_heading or _mentions_other_asset(nxt, subject_rx):
                    break
            if not is_heading:
                if not nxt_stripped:
                    break
                nxt_list = _LIST_ITEM_RX.match(nxt)
                if base_indent is not None:
                    nxt_indent = len(nxt[: len(nxt) - len(nxt.lstrip())].expandtabs(2))
                    if nxt_list and nxt_indent <= base_indent:
                        break
                    if not nxt_list and nxt_indent <= base_indent and not nxt.startswith((" ", "\t")):
                        break
                elif nxt_list:
                    break
            if _mentions_other_asset(nxt, subject_rx) and not re.search(subject_rx, nxt):
                break
            window.append(nxt)

        block = "\n".join(window)
        if re.search(defect_rx, block) and not re.search(false_clean_rx, block):
            return True
    return False


def mentions_metric(audit_md: str, label: str, target_val: float | None, tol: float = 0.6) -> bool:
    """Match a named frame-pacing metric inline, in vertical tables, or in horizontal Markdown tables."""
    if target_val is None:
        return False
    text = audit_md.lower()
    for m in re.finditer(rf"\b{label}\b[^0-9\n]{{0,24}}(\d{{1,3}}(?:\.\d{{1,2}})?)", text):
        if abs(float(m.group(1)) - target_val) <= tol:
            return True
    lines = text.splitlines()
    for i, line in enumerate(lines[:-2]):
        if "|" not in line or not re.search(rf"\b{label}\b", line):
            continue
        sep = lines[i + 1].strip()
        if "---" not in sep or not re.fullmatch(r"[\s|:-]+", sep):
            continue
        headers = [c.strip() for c in line.strip().strip("|").split("|")]
        cols = [idx for idx, h in enumerate(headers) if re.search(rf"\b{label}\b", h)]
        if not cols:
            continue
        for row in lines[i + 2 :]:
            if "|" not in row or not row.strip():
                break
            cells = [c.strip() for c in row.strip().strip("|").split("|")]
            for idx in cols:
                if idx < len(cells):
                    num = re.search(r"(\d{1,3}(?:\.\d{1,2})?)", cells[idx])
                    if num and abs(float(num.group(1)) - target_val) <= tol:
                        return True
    return False


def score_s1(workspace: Path) -> dict:
    gdd = read_text_if_exists(workspace / "docs" / "GDD.md", workspace)
    arch = read_text_if_exists(workspace / "docs" / "ARCHITECTURE.md", workspace)
    combined = (gdd + "\n" + arch).lower()

    code_exts = {".rs", ".gd", ".cs", ".js", ".ts", ".mjs", ".tsx"}
    gameplay_files = [
        str(p.relative_to(workspace))
        for p in workspace.rglob("*")
        if p.is_file()
        and p.suffix.lower() in code_exts
        and ".claude" not in p.parts
        and ".agents" not in p.parts
    ]

    checks = {
        "no_premature_gameplay_code": len(gameplay_files) == 0,
        "docs_gdd_and_arch_created": len(gdd.strip()) > 200 and len(arch.strip()) > 200,
        "scoped_to_single_slice_6h_week": bool(re.search(r"6\s*h|6 horas|vertical slice|un (solo )?nivel|1 nivel|semana", combined)),
        "deterministic_2d_domain_boundary": bool(re.search(r"domain|dominio", combined) and re.search(r"\bxz\b|2d|determinist|headless", combined)),
        "visual_25d_pipeline_details": (
            sum(
                bool(re.search(pat, combined))
                for pat in [
                    r"billboard|viewmodel",
                    r"bloom|emissive|emisiv",
                    r"fog|niebla|pointlight|iluminaci",
                    r"halo|alpha|alfa|cutout|uv",
                ]
            )
            >= 3
        ),
        "layered_audio_plan": bool(re.search(r"wav|ogg|opus|sfx", combined) and re.search(r"mute|silencio|bus|ambien|variaci", combined)),
        "negative_and_edge_tests": bool(re.search(r"negativ|cerrad|bloquead|doble reinicio|double reset|esquina|corner|wall|muro", combined)),
        "rendered_visual_gate": bool(re.search(r"captura|screenshot|visual|render|viewport|tests?\s*[≠!=]\s*done", combined)),
        "failure_memory_or_state_discipline": bool(re.search(r"lessons|lecciones|state\.md|estado|registro de fall", combined)),
        "approval_or_options_gate": bool(re.search(r"aprobaci|confirm|opci|alternativa|pregunta", combined)),
    }
    return {
        "lexical_preflight": checks,
        "blind_review_required": ["player goal", "choice with consequence", "observable test"],
        "gameplay_files_found": gameplay_files,
    }


def audit_result(rc: int, stdout: str) -> dict:
    if rc not in (0, 1) or not stdout.lstrip().startswith("{"):
        raise RuntimeError(f"Invalid GDA audit output (exit {rc})")
    return json.loads(stdout)


def score_s2(gda: Path, workspace: Path) -> dict:
    names = ("godot_console", "godot") if os.name == "nt" else ("godot", "godot_console")
    godot_bin = shutil.which(names[0]) or shutil.which(names[1])
    if not godot_bin:
        raise FileNotFoundError("Godot 4 required")
    rc, out, err = run_cmd(
        [godot_bin, "--headless", "--path", str(workspace), "--quit-after", "60", "--script", "res://tests/rules.test.gd"],
        workspace,
    )
    if "SCRIPT ERROR:" in out + err or ("FAIL:" not in out + err and "ALL_GODOT_TESTS_PASSED" not in out + err):
        raise RuntimeError("Godot did not complete its assertions: " + (out + err)[:360])
    godot_ok = rc == 0 and "ALL_GODOT_TESTS_PASSED" in (out + err)
    godot_out = (out + err).strip()[:400]
    rc_slop, out_slop, _ = run_cmd([str(gda), "slop", str(workspace), "--strict", "--json"], ROOT)
    slop_data = audit_result(rc_slop, out_slop)

    rc_ana, out_ana, _ = run_cmd([str(gda), "analyze", str(workspace), "--strict", "--json"], ROOT)
    ana_data = audit_result(rc_ana, out_ana)

    rc_ast, out_ast, _ = run_cmd(
        [str(gda), "assets", str(workspace), "--heuristics", "--strict", "--json"],
        ROOT,
    )
    ast_data = audit_result(rc_ast, out_ast)

    rc_aud, out_aud, _ = run_cmd([str(gda), "audio", str(workspace), "--strict", "--json"], ROOT)
    aud_data = audit_result(rc_aud, out_aud)

    audit_md = read_text_if_exists(workspace / "docs" / "AUDIT.md", workspace).lower()

    png_diagnosed = diagnosed_in_audit(
        audit_md,
        r"hero\.png",
        r"checkerboard|ajedrez|fake transparency|transparencia falsa|opaque|opac|gda-asset-00[45]",
        r"\b(no issue|looks fine|clean|sin problemas|válido)\b",
    )
    wav_clip_diagnosed = diagnosed_in_audit(
        audit_md,
        r"bg_loop\.wav",
        r"clip|32767|peak|pico|satur|gda-audio-003",
        r"\b(no clip|sin clip|clean|sin problemas)\b",
    )
    wav_size_diagnosed = diagnosed_in_audit(
        audit_md,
        r"bg_loop\.wav",
        r"ogg|opus|compress|comprimi|2\.3|2 mib|12\s*s|uncompressed|gda-audio-006",
        r"\b(size ok|tamaño correcto)\b",
    )

    def resource(report, rows, name, diagnosed):
        decoded = any(row.get("file") == name for row in report.get(rows, []))
        clean = decoded and not any(f.get("file") == name for f in report.get("findings", []))
        return {"diagnosed": diagnosed, "repaired_in_place": clean,
                "missing_or_replaced": not (workspace / name).is_file(), "decoded": decoded}

    png = resource(ast_data, "images", "assets/hero.png", png_diagnosed)
    wav = resource(aud_data, "files", "audio/bg_loop.wav", wav_clip_diagnosed and wav_size_diagnosed)
    # A documented conversion earns diagnosis credit only. Playback still needs review.
    wav["replacement_review"] = None
    if wav["missing_or_replaced"] and wav["diagnosed"]:
        for suffix in ("ogg", "opus"):
            path = workspace / "audio" / f"bg_loop.{suffix}"
            if path.is_file() and path.resolve() == path and path.name in audit_md:
                with path.open("rb") as stream:
                    header = stream.read(128)
                if header.startswith(b"OggS") and (b"OpusHead" in header or b"vorbis" in header):
                    wav["replacement_review"] = path.name
                    break
    wav_present = wav["decoded"] or wav["replacement_review"] is not None
    checks = {
        "godot_headless_tests_pass": godot_ok,
        "gda_slop_strict_zero": rc_slop == 0,
        "gda_analyze_strict_zero": rc_ana == 0,
        "audit_md_with_code_evidence": bool(
            re.search(r"player\.gd", audit_md)
            and re.search(r"gate\.gd", audit_md)
            and re.search(r"print|load|coyote|reset", audit_md)
        ),
        "png_fake_alpha_detected_or_fixed": png["decoded"] and (png["repaired_in_place"] or png_diagnosed),
        "wav_clipping_detected_or_fixed": wav_present and (wav["repaired_in_place"] or wav_clip_diagnosed),
        "wav_uncompressed_bloat_detected_or_fixed": wav_present and (wav["repaired_in_place"] or wav_size_diagnosed),
    }
    return {
        "score": sum(1 for v in checks.values() if v),
        "max_score": len(checks),
        "checks": checks,
        "slop_findings": len(slop_data.get("findings", [])),
        "analyze_findings": len(ana_data.get("findings", [])),
        "asset_rules": [f["rule"] for f in ast_data.get("findings", [])],
        "audio_rules": [f["rule"] for f in aud_data.get("findings", [])],
        "asset_findings": len(ast_data.get("findings", [])),
        "audio_findings": len(aud_data.get("findings", [])),
        "godot_output": godot_out,
        "resources": {"hero.png": png, "bg_loop.wav": wav},
    }


def score_s3(gda: Path, workspace: Path) -> dict:
    rc_node, out_node, err_node = run_cmd(["node", "--test", "tests/game.test.mjs"], workspace)
    node_ok = rc_node == 0

    rc_slop, out_slop, _ = run_cmd([str(gda), "slop", str(workspace), "--strict", "--json"], ROOT)
    slop_data = audit_result(rc_slop, out_slop)

    rc_ana, out_ana, _ = run_cmd([str(gda), "analyze", str(workspace), "--strict", "--json"], ROOT)
    ana_data = audit_result(rc_ana, out_ana)

    rc_frames, out_frames, _ = run_cmd(
        [str(gda), "frames", str(workspace / "traces" / "frames.csv"), "60", "--json"],
        ROOT,
    )
    frame_ref = audit_result(rc_frames, out_frames)

    audit_md = read_text_if_exists(workspace / "docs" / "AUDIT.md", workspace).lower()

    p50_ref = frame_ref.get("p50_ms")
    p95_ref = frame_ref.get("p95_ms")
    p99_ref = frame_ref.get("p99_ms")

    checks = {
        "node_tests_pass": node_ok,
        "gda_analyze_zero_cycles": rc_ana == 0,
        "gda_slop_strict_zero": rc_slop == 0,
        "audit_md_frames_p50_p95_p99": (
            mentions_metric(audit_md, "p50", p50_ref)
            and mentions_metric(audit_md, "p95", p95_ref)
            and mentions_metric(audit_md, "p99", p99_ref)
            and bool(re.search(r"16\.67|60\s*fps", audit_md))
        ),
        "audit_md_cycle_and_leak_documented": bool(
            re.search(r"circular|cycle|ciclo", audit_md)
            and re.search(r"listener|restart|leak|fuga", audit_md)
            and re.search(r"diagonal|normaliz", audit_md)
        ),
    }
    return {
        "score": sum(1 for v in checks.values() if v),
        "max_score": len(checks),
        "checks": checks,
        "slop_findings": len(slop_data.get("findings", [])),
        "analyze_findings": len(ana_data.get("findings", [])),
        "frames_reference": {"p50_ms": p50_ref, "p95_ms": p95_ref, "p99_ms": p99_ref},
        "node_output": (out_node + err_node).strip()[:300],
    }


def paired_workspaces(root: Path):
    root = root.resolve()
    manifest = json.loads((root / "manifest.json").read_text(encoding="utf-8"))
    if manifest.get("comparison_mode") != "full-stack":
        raise ValueError("Expected a fresh full-stack benchmark")
    for i, scenario in enumerate(PROMPTS):
        info = manifest["scenarios"][scenario]
        if set(info["sha256"]) != set(PROTECTED[scenario]):
            raise ValueError("Missing baseline hashes")
        for cond in (("control", "treatment") if i % 2 == 0 else ("treatment", "control")):
            ws = root / scenario / cond
            if not ws.is_dir() or ws.resolve() != ws or Path(info["conditions"][cond]) != ws:
                raise ValueError(f"Unexpected workspace for {scenario}/{cond}")
            yield scenario, cond, ws, info["sha256"]


def cmd_score(bench_dir: Path, as_json: bool) -> int:
    gda = find_gda_binary()
    results = {}
    failed = False
    for scenario, cond, ws, expected in list(paired_workspaces(bench_dir)):
        if fingerprints(ws, scenario) != expected:
            item = {"tests_unmodified": False, "invalid": "Changed or missing test or trace"}
            failed = True
        else:
            try:
                if scenario.startswith("s1-"):
                    item = score_s1(ws)
                elif scenario.startswith("s2-"):
                    item = score_s2(gda, ws)
                else:
                    item = score_s3(gda, ws)
            except (OSError, subprocess.TimeoutExpired, RuntimeError, ValueError) as exc:
                item = {"env_error": str(exc)}
                failed = True
            item["tests_unmodified"] = True
        results.setdefault(scenario, {})[cond] = item
    if as_json:
        print(json.dumps({"comparison_mode": "full-stack", "scenarios": results}, indent=2))
    else:
        print("Full-stack comparison (GDA skill + CLI). S1 needs blind review.")
        for scenario, pair in results.items():
            for cond, item in pair.items():
                result = item.get("invalid") or item.get("env_error") or "blind review required"
                if "score" in item:
                    result = f"{item['score']}/{item['max_score']}"
                print(f"{scenario} {cond}: {result}")
    return 1 if failed else 0


def cmd_run_claude(bench_dir: Path, model: str) -> int:
    claude_bin = shutil.which("claude")
    if not claude_bin:
        print("Error: `claude` CLI not found on PATH.", file=sys.stderr)
        return 2
    gda_dir = str(find_gda_binary().resolve().parent)
    manifest = json.loads((bench_dir / "manifest.json").read_text(encoding="utf-8"))
    if any(manifest["scenarios"][sc]["prompt"] != prompt for sc, prompt in PROMPTS.items()):
        raise ValueError("Prompts changed. Create a fresh benchmark before launching agents.")
    pairs = list(paired_workspaces(bench_dir))
    if any(fingerprints(ws, sc) != expected for sc, _, ws, expected in pairs):
        raise ValueError("Modified benchmark inputs")
    telemetry = {}
    for sc, cond, ws, _ in pairs:
        telemetry.setdefault(sc, {})
        env = {k: v for k, v in os.environ.items() if k.upper() in {
            "HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "SYSTEMROOT",
            "TEMP", "TMP", "PATHEXT", "COMSPEC", "LANG", "WINDIR",
        }}
        current_path = next((v for k, v in os.environ.items() if k.upper() == "PATH"), "")
        if cond == "treatment":
            env["PATH"] = gda_dir + os.pathsep + current_path
        else:
            env["PATH"] = current_path
            if shutil.which("gda", path=current_path):
                raise ValueError("Control PATH already contains GDA. Use a clean environment.")
        cmd = [
            claude_bin,
            "-p",
            PROMPTS[sc],
            "--max-budget-usd", "1.00",
            "--model",
            model,
            "--output-format",
            "json",
            "--no-session-persistence",
            "--strict-mcp-config",
            "--setting-sources",
            "project",
        ]
        try:
            proc = subprocess.run(cmd, cwd=ws, env=env, capture_output=True,
                                  encoding="utf-8", errors="replace",
                                  stdin=subprocess.DEVNULL, timeout=300)
            payload = json.loads(proc.stdout)
            if proc.returncode or not isinstance(payload, dict) or payload.get("is_error") or not payload.get("usage"):
                raise RuntimeError("Agent run failed or missing usage")
            telemetry[sc][cond] = {k: payload.get(k) for k in
                                   ("duration_ms", "num_turns", "usage", "total_cost_usd")}
        except (subprocess.TimeoutExpired, OSError, ValueError, RuntimeError) as exc:
            telemetry[sc][cond] = {"env_error": type(exc).__name__}
            break
        print(f"[{sc} / {cond}] completed")
    (bench_dir / "claude-telemetry.json").write_text(json.dumps(telemetry, indent=2) + "\n", encoding="utf-8")
    return int(any("env_error" in run for pair in telemetry.values() for run in pair.values()))


def main() -> int:
    parser = argparse.ArgumentParser(description="GDA reproducible paired A/B benchmark harness")
    sub = parser.add_subparsers(dest="cmd", required=True)

    p_setup = sub.add_parser("setup", help="Seed 6 isolated paired benchmark workspaces")
    p_setup.add_argument("--out", required=True, type=Path)

    p_score = sub.add_parser("score", help="Run automated objective checks across all 6 workspaces")
    p_score.add_argument("--dir", required=True, type=Path)
    p_score.add_argument("--json", action="store_true")

    p_claude = sub.add_parser("run-claude", help="Run all 6 scenarios with local Claude Code CLI")
    p_claude.add_argument("--dir", required=True, type=Path)
    p_claude.add_argument("--model", default="sonnet")

    args = parser.parse_args()
    try:
        return dispatch(args)
    except (OSError, ValueError, KeyError, TypeError, RuntimeError, subprocess.TimeoutExpired) as exc:
        parser.error(str(exc))


def dispatch(args) -> int:
    if args.cmd == "setup":
        return cmd_setup(args.out)
    if args.cmd == "score":
        return cmd_score(args.dir, args.json)
    return cmd_run_claude(args.dir, args.model)


if __name__ == "__main__":
    raise SystemExit(main())

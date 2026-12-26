#!/usr/bin/env python3
"""Render the neema architecture map with Penseli.

Requires Penseli: https://github.com/zuck30/penseli

  pip install -e ../penseli
  python3 scripts/architecture-map.py

Writes assets/architecture-map.png.
"""

import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Noteworthy lives in /System/Library/Fonts on recent macOS releases, while
# Penseli's bundled default candidate still points at the Supplemental path.
if not Path("/System/Library/Fonts/Supplemental/Noteworthy.ttc").exists():
    if Path("/System/Library/Fonts/Noteworthy.ttc").exists():
        os.environ.setdefault("PENSELI_FONT", "/System/Library/Fonts/Noteworthy.ttc")
        os.environ.setdefault("PENSELI_FONT_BOLD_INDEX", "1")
        os.environ.setdefault("PENSELI_FONT_LIGHT_INDEX", "0")

from penseli import BLUE, ORANGE, WHITE, Canvas

OUT = ROOT / "assets" / "architecture-map.png"

cv = Canvas(2040, 1370)

# ---------------------------------------------------------------- header ----
cv.text(1020, 70, "neema architecture", 54, WHITE)
cv.text(
    1020,
    132,
    "a rust workbench for files, code and cli agents",
    29,
    BLUE,
)

# ---------------------------------------------------------- main frames ----
cv.dashed_rect(32, 180, 736, 1060, WHITE, 3.2, 1.2, 1)
cv.dashed_rect(766, 180, 1066, 1060, WHITE, 3.2, 1.2, 2)
cv.dashed_rect(1096, 180, 2008, 1060, WHITE, 3.2, 1.2, 3)

cv.text(58, 220, "leptos ui + wasm", 32, WHITE, anchor="lm")
cv.text(916, 220, "tauri ipc", 32, WHITE)
cv.text(1122, 220, "tauri backend + rust", 32, WHITE, anchor="lm")

# ------------------------------------------------------------ frontend ----
# workbench shell
cv.rect(56, 260, 712, 660, BLUE, 4.8, 1.5, 10)
cv.text(384, 302, "workbench shell", 36, BLUE)

cards = [
    (78, 342, 375, 476, "explorer", "lazy tree + git", "icons + rename", 20),
    (393, 342, 690, 476, "editor", "tabs + syntax + find", "previews + assists", 22),
    (78, 496, 375, 630, "terminal", "split panes + xterm.js", "fullscreen handoff", 24),
    (393, 496, 690, 630, "overlays", "palette + file finder", "themes + settings", 26),
]
for x1, y1, x2, y2, title, line1, line2, seed in cards:
    cv.rect(x1, y1, x2, y2, BLUE, 4.2, 1.4, seed)
    cx = (x1 + x2) / 2
    cv.text(cx, y1 + 43, title, 29, BLUE)
    cv.text(cx, y1 + 86, line1, 23, WHITE, bold=False)
    cv.text(cx, y1 + 116, line2, 23, WHITE, bold=False)

# state, themes and layout
cv.rect(56, 680, 712, 858, BLUE, 4.8, 1.5, 30)
cv.text(384, 720, "state, themes + layout", 35, BLUE)
cv.text(384, 762, "stores: folder + tabs + terminals + recents", 24, WHITE, bold=False)
cv.text(384, 796, "assists: completion + signatures + rename", 24, WHITE, bold=False)
cv.text(384, 830, "39 themes + tokens + regions + profiles + wallpaper", 24, WHITE, bold=False)

# webview bridge
cv.rect(56, 878, 712, 1040, BLUE, 4.8, 1.5, 32)
cv.text(384, 918, "webview bridge", 35, BLUE)
cv.text(384, 958, "tauri_api.rs: typed invoke + event listeners", 23, WHITE, bold=False)
cv.text(384, 990, "xterm_bridge.js: xterm.js + fit + alt-screen", 23, WHITE, bold=False)
cv.text(384, 1022, "bridge/mod.rs: window.__neema bindings", 23, WHITE, bold=False)

# --------------------------------------------------------------- ipc ----
# commands
cv.rect(792, 270, 1040, 620, ORANGE, 4.8, 1.5, 40)
cv.text(916, 312, "commands", 36, ORANGE)
cv.text(916, 350, "frontend -> backend", 22, ORANGE, bold=False)
commands = [
    "open_folder + list_dir",
    "read_file + write_file",
    "search_files + replace",
    "spawn_shell + write_pty",
    "resize_pty + kill_pty",
    "get_bootstrap + git_status",
]
for index, command in enumerate(commands):
    cv.text(916, 404 + index * 38, command, 22, WHITE, bold=False)

# events
cv.rect(792, 650, 1040, 1040, ORANGE, 4.8, 1.5, 50)
cv.text(916, 692, "events", 36, ORANGE)
cv.text(916, 730, "backend -> frontend", 22, ORANGE, bold=False)
cv.text(916, 794, "pty_output", 30, WHITE)
cv.text(916, 844, "pty_exit", 30, WHITE)
cv.text(916, 894, "fs_changed", 30, WHITE)
cv.text(916, 954, "batched pty bytes", 22, BLUE, bold=False)
cv.text(916, 990, "affected dirs + files", 22, BLUE, bold=False)
cv.text(916, 1026, "git + tab refresh", 22, BLUE, bold=False)

# ipc flow arrows
cv.arrow((736, 445), (792, 445), WHITE, 4.6, 1.2, 60, head=24)
cv.arrow((1040, 445), (1096, 445), WHITE, 4.6, 1.2, 62, head=24)
cv.arrow((1096, 820), (1040, 820), WHITE, 4.6, 1.2, 64, head=24)
cv.arrow((792, 820), (736, 820), WHITE, 4.6, 1.2, 66, head=24)

# ------------------------------------------------------------- backend ----
# app core
cv.rect(1120, 258, 1984, 394, WHITE, 4.8, 1.5, 70)
cv.text(1552, 294, "app core: lib.rs + commands.rs", 32, WHITE)
cv.text(1552, 334, "AppState: root + watcher + pty sessions + recents", 23, WHITE, bold=False)
cv.text(1552, 368, "plugins: dialog + process + signed updater", 23, WHITE, bold=False)

# workspace service
cv.rect(1120, 412, 1572, 984, WHITE, 4.8, 1.5, 80)
cv.text(1346, 456, "workspace service", 36, WHITE)
workspace_rows = [
    ("tree.rs", "lazy directory listing, paging, filters"),
    ("files.rs", "read, write, create, rename inside root"),
    ("paths.rs", "canonical root + symlink escape guards"),
    ("search.rs", "content search and replace"),
    ("file_index.rs", "capped index for the quick-open finder"),
    ("git.rs", "branch, dirty files, status markers"),
]
for index, (module, copy) in enumerate(workspace_rows):
    y = 520 + index * 74
    cv.text(1146, y, module, 26, BLUE, anchor="lm")
    cv.text(1146, y + 32, copy, 22, WHITE, bold=False, anchor="lm")

# watch
cv.rect(1594, 412, 1984, 592, WHITE, 4.6, 1.5, 100)
cv.text(1789, 452, "watch.rs", 32, BLUE)
cv.text(1789, 494, "notify recursive watcher", 22, WHITE, bold=False)
cv.text(1789, 528, "160 ms debounce", 22, WHITE, bold=False)
cv.text(1789, 562, "watches folder + emits fs_changed", 21, WHITE, bold=False)

# assets and wallpaper
cv.rect(1594, 610, 1984, 756, WHITE, 4.6, 1.5, 110)
cv.text(1789, 648, "assets.rs + wallpaper.rs", 30, BLUE)
cv.text(1789, 690, "scoped media protocol", 22, WHITE, bold=False)
cv.text(1789, 724, "wallpaper store + cleanup", 22, WHITE, bold=False)

# pty and agent detection
cv.rect(1594, 774, 1984, 1014, WHITE, 4.6, 1.5, 120)
cv.text(1789, 812, "pty.rs + agent.rs", 32, BLUE)
cv.text(1789, 856, "portable-pty login shell", 22, WHITE, bold=False)
cv.text(1789, 890, "spawn + write + resize + kill", 22, WHITE, bold=False)
cv.text(1789, 924, "batched output -> pty_output", 22, WHITE, bold=False)
cv.text(1789, 958, "agent detection from process tree", 22, WHITE, bold=False)
cv.text(1789, 990, "opencode + claude + codex", 22, WHITE, bold=False)

# ----------------------------------------------------- external systems ----
# workspace folder
cv.rect(1118, 1128, 1574, 1312, ORANGE, 4.6, 1.5, 140)
# little folder glyph
folder = [
    ((1154, 1186), (1188, 1186)),
    ((1188, 1186), (1199, 1198)),
    ((1199, 1198), (1238, 1198)),
    ((1238, 1198), (1238, 1250)),
    ((1238, 1250), (1154, 1250)),
    ((1154, 1250), (1154, 1186)),
]
for index, (start, end) in enumerate(folder):
    cv.line(start, end, ORANGE, 4.4, 1.2, 142 + index)
cv.text(1392, 1184, "workspace folder", 30, ORANGE)
cv.text(1392, 1234, "canonical root", 23, WHITE, bold=False)
cv.text(1392, 1270, "files + git metadata", 23, WHITE, bold=False)

# login shell and cli agents
cv.rect(1594, 1128, 1984, 1312, ORANGE, 4.6, 1.5, 160)
cv.text(1789, 1176, "login shell + cli agents", 28, ORANGE)
cv.text(1789, 1224, "real pty + fullscreen handoff", 22, WHITE, bold=False)
cv.text(1789, 1264, "$ opencode + claude + codex", 23, BLUE, bold=False)

# arrows to external systems
cv.arrow((1346, 984), (1346, 1128), WHITE, 4.8, 1.3, 170, head=26)
cv.text(1362, 1098, "file ops + watch", 20, BLUE, bold=False, anchor="lm")

cv.arrow((1789, 1014), (1789, 1128), WHITE, 4.8, 1.3, 172, head=26)
cv.text(1805, 1098, "pty i/o", 20, BLUE, bold=False, anchor="lm")

# ------------------------------------------------------------- caption ----
cv.text(549, 1168, "one tauri app, two rust layers", 33, WHITE)
cv.text(549, 1224, "leptos renders the workbench in wasm", 25, BLUE, bold=False)
cv.text(549, 1262, "typed ipc commands + events are the seam", 25, BLUE, bold=False)
cv.text(549, 1300, "the backend owns files, shells and the watcher", 25, BLUE, bold=False)

cv.save(OUT)
print(f"wrote {OUT}")

#!/usr/bin/env python3
"""Render the README tables as Penseli diagrams.

Requires Penseli: https://github.com/zuck30/penseli

  pip install -e ../penseli
  python3 scripts/readme-diagrams.py

Writes:
  assets/what-neema-does.png
  assets/backend-commands.png
  assets/workflow.png
  assets/shortcuts.png
  assets/performance-notes.png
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

ASSETS = ROOT / "assets"


def header(cv, title, subtitle, width):
    cv.text(width / 2, 64, title, 54, WHITE)
    cv.text(width / 2, 126, subtitle, 28, BLUE)


def centered_lines(cv, cx, start_y, lines, size, color=WHITE, step=30, bold=False):
    for index, line in enumerate(lines):
        cv.text(cx, start_y + index * step, line, size, color, bold=bold)


# --------------------------------------------------------------------------
# what neema does
# --------------------------------------------------------------------------


def render_features():
    width, height = 2040, 1320
    cv = Canvas(width, height)
    header(
        cv,
        "what neema does",
        "files, code and cli agents as the whole interface",
        width,
    )

    columns = [
        (
            "workbench + terminal",
            [
                (
                    "workbench shell",
                    [
                        "vs code-style workbench",
                        "native overlay title bar + activity bar + explorer",
                        "editor tabs + breadcrumbs + terminal panel + status bar",
                    ],
                ),
                (
                    "multi-tab editor",
                    [
                        "multi-tab editor with dirty state + cmd+S save",
                        "line numbers + current-line highlight + Ln / Col cursor",
                        "markdown preview cmd+shift+V",
                        "syntax coloring for common languages",
                    ],
                ),
                (
                    "real terminal",
                    [
                        "real integrated terminal: login shell on a pty",
                        "TERM=xterm-256color + resize + colors + mouse",
                        "bracketed paste + vim + htop + cli agents",
                        "running cli agent detected from the pty process tree",
                        "opencode + mimocode + claude + codex shown by Terminal",
                    ],
                ),
                (
                    "splits + fullscreen handoff",
                    [
                        "cmd+\\ splits the terminal side by side",
                        "every pane is its own shell session",
                        "several terminals, sessions and agents at once",
                        "full-screen handoff: alt-screen hides the editor",
                        "and sends all keys straight to the pty until exit",
                    ],
                ),
            ],
        ),
        (
            "workspace + layout",
            [
                (
                    "lazy explorer",
                    [
                        "opens folders lazily, folders first, hides dotfiles",
                        "skips noisy folders: .git, node_modules, dist",
                        "pages at 500 entries; creates new files + folders",
                        "inline rename with Enter on hovered + focused files",
                        "macOS-style folder icons + vscode-icons language icons",
                    ],
                ),
                (
                    "live workspace updates",
                    [
                        "one recursive watcher refreshes only affected dirs",
                        "ignores access events + noisy folders",
                        "160 ms debounce",
                        "reloads open editor tabs when files change on disk",
                    ],
                ),
                (
                    "folder workflows",
                    [
                        "native folder picker + drag and drop",
                        "recent folders menu",
                        "reopens the last folder automatically",
                    ],
                ),
                (
                    "regions + layouts",
                    [
                        "kde plasma-style regions: title bar, activity bar,",
                        "explorer, editor, bottom panel + status bar",
                        "move, resize, hide, dock or float every region",
                        "save, load, export + import named layout profiles",
                        "collapse hidden panels without leaving gaps",
                    ],
                ),
            ],
        ),
        (
            "themes, look + updates",
            [
                (
                    "39 built-in themes",
                    [
                        "39 built-in: 18 nvchad/base46 + 17 vs code + 4 neema",
                        "gallery previews: miniature editor + palette",
                        "cmd+shift+P > Preferences: Color Theme",
                        "arrows preview + Enter applies + Esc reverts",
                    ],
                ),
                (
                    "live theme editor",
                    [
                        "cmd+, opens the live theme editor",
                        "colors + fonts + font sizes + icon size + density",
                        "corners + transparency + blur + border + UI scale",
                        "60 bundled coding fonts + mono font pickers",
                        "theme JSON import/export + named workbench profiles",
                    ],
                ),
                (
                    "look + feel",
                    [
                        "oxanium interface font + flat icon buttons",
                        "39 themes: dark, light, high contrast + colorful",
                        "file tree icons: language colors, theme text or accent",
                        "custom folder tint",
                    ],
                ),
                (
                    "built-in updates",
                    [
                        "checks GitHub releases on launch",
                        "update card when a newer version is available",
                        "downloads + verifies the signature",
                        "installs on restart without reinstalling",
                    ],
                ),
            ],
        ),
    ]

    frame_top, frame_bottom = 176, 1296
    cards_top, cards_bottom = 252, 1268

    for column_index, (column_title, cards) in enumerate(columns):
        x1 = 36 + column_index * 664
        x2 = x1 + 640
        cx = (x1 + x2) / 2
        cv.dashed_rect(x1, frame_top, x2, frame_bottom, WHITE, 3.0, 1.2, column_index + 1)
        cv.text(cx, 218, column_title, 30, ORANGE)

        heights = [100 + 31 * len(lines) for _, lines in cards]
        gap = (cards_bottom - cards_top - sum(heights)) / max(1, len(cards) - 1)
        y = cards_top
        for card_index, ((title, lines), card_height) in enumerate(zip(cards, heights)):
            card_x1, card_x2 = x1 + 24, x2 - 24
            cv.rect(
                card_x1,
                y,
                card_x2,
                y + card_height,
                BLUE,
                4.4,
                1.4,
                20 + column_index * 10 + card_index,
            )
            card_cx = (card_x1 + card_x2) / 2
            cv.text(card_cx, y + 40, title, 29, BLUE)
            centered_lines(cv, card_cx, y + 82, lines, 22, WHITE, 31)
            y += card_height + gap

    out = ASSETS / "what-neema-does.png"
    cv.save(out)
    print(f"wrote {out}")


# --------------------------------------------------------------------------
# backend commands
# --------------------------------------------------------------------------


def draw_command_card(cv, x1, y1, x2, y2, title, rows, color, event_card, seed):
    cv.rect(x1, y1, x2, y2, color, 4.4, 1.4, seed)
    cx = (x1 + x2) / 2
    cv.text(cx, y1 + 34, title, 30, color)

    row_top = y1 + 62
    for index, (name, purpose) in enumerate(rows):
        y = row_top + index * 62
        if event_card:
            cv.text(x1 + 32, y + 18, name, 24, WHITE, anchor="lm")
            cv.text(x1 + 32, y + 45, purpose, 21, BLUE, bold=False, anchor="lm")
        else:
            cv.text(x1 + 32, y + 18, name, 23, BLUE, anchor="lm")
            cv.text(x1 + 32, y + 45, purpose, 21, WHITE, bold=False, anchor="lm")


def render_backend_commands():
    width, height = 2040, 1320
    cv = Canvas(width, height)
    header(
        cv,
        "backend commands",
        "the typed commands the leptos frontend invokes on the rust backend",
        width,
    )

    left_groups = [
        (
            "folders + app",
            [
                ("pick_folder()", "native folder picker"),
                (
                    "open_folder(path)",
                    "validate, canonicalize, remember and watch a folder",
                ),
                (
                    "get_bootstrap()",
                    "last folder, recent folders and shell name",
                ),
                ("git_status()", "branch, dirty state and changed files"),
            ],
        ),
        (
            "tree + files",
            [
                (
                    "list_dir(path, show_hidden, offset, limit)",
                    "page one directory lazily",
                ),
                (
                    "read_file(path)",
                    "read a utf-8 text file inside the opened folder",
                ),
                (
                    "write_file(path, content)",
                    "save utf-8 text inside the opened folder",
                ),
                (
                    "create_entry(parent_path, name, is_dir)",
                    "create a file or folder in the opened root",
                ),
                (
                    "rename_entry(path, new_name)",
                    "rename a file or folder in the opened root",
                ),
            ],
        ),
        (
            "search + finder",
            [
                (
                    "list_workspace_files()",
                    "capped file index for the quick-open finder",
                ),
                (
                    "search_files(query, match_case)",
                    "search file contents inside the opened root",
                ),
                (
                    "replace_files(query, replacement, match_case)",
                    "replace matches across files inside the root",
                ),
            ],
        ),
    ]

    right_groups = [
        (
            "terminal + agents",
            [
                (
                    "spawn_shell(cwd, cols, rows, pane_key)",
                    "start the login shell session, returns session_id",
                ),
                ("write_pty(session_id, data)", "write base64 bytes to the pty"),
                ("resize_pty(session_id, cols, rows)", "resize the pty window"),
                ("kill_pty(session_id)", "stop a shell session cleanly"),
                (
                    "terminal_agent(session_id)",
                    "name of the cli agent running under the shell, if any",
                ),
            ],
        ),
        (
            "wallpaper",
            [
                (
                    "pick_wallpaper()",
                    "pick an image and copy it into the wallpaper cache",
                ),
                (
                    "get_wallpaper()",
                    "load the active wallpaper + clean unreferenced copies",
                ),
                (
                    "commit_wallpaper(path, name)",
                    "make a copied wallpaper active, or clear it",
                ),
                (
                    "discard_wallpaper()",
                    "clean unreferenced wallpaper copies",
                ),
            ],
        ),
        (
            "events",
            [
                (
                    "pty_output",
                    "batched base64 pty bytes at most once per 8 ms or 256 kb",
                ),
                ("pty_exit", "session id, pane key + exit code"),
                ("fs_changed", "affected dirs + changed files + git_changed"),
            ],
        ),
    ]

    frame_top, frame_bottom = 176, 1276
    cards_top, cards_bottom = 252, 1250

    for column_index, (column_title, groups) in enumerate(
        [
            ("workspace + files", left_groups),
            ("terminal + wallpaper + events", right_groups),
        ]
    ):
        x1 = 32 + column_index * 998
        x2 = x1 + 978
        cv.dashed_rect(
            x1,
            frame_top,
            x2,
            frame_bottom,
            WHITE,
            3.0,
            1.2,
            column_index + 1,
        )
        cv.text(x1 + 30, 218, column_title, 30, ORANGE, anchor="lm")

        heights = [56 + 62 * len(rows) + 14 for _, rows in groups]
        gap = (cards_bottom - cards_top - sum(heights)) / max(1, len(groups) - 1)
        y = cards_top
        for group_index, ((title, rows), card_height) in enumerate(
            zip(groups, heights)
        ):
            event_card = title == "events"
            color = ORANGE if event_card else BLUE
            draw_command_card(
                cv,
                x1 + 26,
                y,
                x2 - 26,
                y + card_height,
                title,
                rows,
                color,
                event_card,
                40 + column_index * 20 + group_index,
            )
            y += card_height + gap

    out = ASSETS / "backend-commands.png"
    cv.save(out)
    print(f"wrote {out}")


# --------------------------------------------------------------------------
# workflow
# --------------------------------------------------------------------------


def draw_workflow_card(cv, x1, y1, x2, y2, index, title, tagline, bullets):
    cv.rect(x1, y1, x2, y2, BLUE, 4.8, 1.5, 10 + index * 7)
    cx = (x1 + x2) / 2
    cv.text(cx, y1 + 54, title, 38, BLUE)
    cv.text(cx, y1 + 96, tagline, 22, ORANGE, bold=False)

    text_x = x1 + 58
    y = y1 + 148
    for bullet_index, bullet in enumerate(bullets):
        cv.line(
            (text_x, y + 1),
            (text_x + 20, y + 1),
            ORANGE,
            4.0,
            0.9,
            200 + index * 20 + bullet_index,
            overshoot=1.0,
        )
        cv.text(text_x + 36, y, bullet, 23, WHITE, bold=False, anchor="lm")
        y += 34
    return y


def render_workflow():
    width, height = 2040, 1180
    cv = Canvas(width, height)
    header(
        cv,
        "my workflow inside neema",
        "lazy tree, focused editor, real terminal + a live watcher",
        width,
    )

    cv.dashed_rect(32, 176, width - 32, height - 60, WHITE, 3.0, 1.2, 1)

    cards = [
        (
            "explorer",
            "lazy tree + inline file ops",
            [
                "opens folders lazily and sorts folders first",
                "hides dotfiles by default",
                "skips noisy folders such as .git, node_modules and dist",
                "pages at 500 entries",
                "creates new files and folders in place",
                "inline rename with Enter on a hovered or focused file",
                "macOS-style folder icons with vscode-icons language icons",
            ],
        ),
        (
            "editor",
            "tabs + syntax + find / replace",
            [
                "keeps multiple tabs with their own unsaved contents",
                "confirms before closing dirty tabs",
                "highlights rust, typescript, javascript, json, css, html,",
                "markdown, python, shell and go",
                "previews images, videos and audio in tabs",
                "finds and replaces with cmd+F (all matches highlighted)",
                "case toggle + replace one or all",
                "saves with cmd+S",
            ],
        ),
        (
            "terminal",
            "real pty + split sessions",
            [
                "runs the login shell from $SHELL on a real pty",
                "shows the shell name (e.g. zsh) next to the terminal icon",
                "detects the cli agent running under it + shows it after Terminal",
                "forwards binary-safe base64 bytes to xterm.js",
                "coalesces resize events in one animation frame",
                "cmd+\\ splits into side-by-side panes, each its own shell",
                "cmd+K clears + cmd+J maximizes the terminal",
                "hands the whole workspace to full-screen apps",
            ],
        ),
        (
            "watcher",
            "filesystem events + debounce",
            [
                "one recursive notify watcher on the opened folder",
                "ignores access events + noisy folders",
                "emits affected parent directories + changed files",
            ],
        ),
    ]

    card_x1s = [(60, 1006), (1034, 1980)]
    row_ys = [(206, 636), (664, 1094)]

    for index, (title, tagline, bullets) in enumerate(cards):
        x1, x2 = card_x1s[index % 2]
        y1, y2 = row_ys[index // 2]
        y = draw_workflow_card(cv, x1, y1, x2, y2, index, title, tagline, bullets)

        if title == "watcher":
            labels = [
                "notify watcher",
                "160 ms debounce",
                "fs_changed",
                "tree + open tabs",
            ]
            box_widths = [172, 198, 152, 198]
            box_height = 52
            gap = 44
            total = sum(box_widths) + gap * (len(labels) - 1)
            bx = (x1 + x2) / 2 - total / 2
            by = y + 36
            for box_index, (label, box_width) in enumerate(zip(labels, box_widths)):
                cv.rect(
                    bx,
                    by,
                    bx + box_width,
                    by + box_height,
                    BLUE,
                    3.6,
                    1.0,
                    300 + box_index,
                )
                cv.text(
                    bx + box_width / 2,
                    by + box_height / 2,
                    label,
                    21,
                    BLUE,
                )
                if box_index < len(labels) - 1:
                    cv.arrow(
                        (bx + box_width + 6, by + box_height / 2),
                        (bx + box_width + gap - 6, by + box_height / 2),
                        WHITE,
                        3.6,
                        0.8,
                        320 + box_index,
                        head=14,
                    )
                bx += box_width + gap

    out = ASSETS / "workflow.png"
    cv.save(out)
    print(f"wrote {out}")


# --------------------------------------------------------------------------
# shortcuts
# --------------------------------------------------------------------------


def draw_shortcut_group(cv, x1, y1, x2, title, rows, seed):
    heights = [max(58, 16 + 27 * len(action)) for _, action in rows]
    y2 = y1 + 66 + sum(heights) + 14
    cv.rect(x1, y1, x2, y2, BLUE, 4.4, 1.4, seed)
    cx = (x1 + x2) / 2
    cv.text(cx, y1 + 36, title, 28, BLUE)

    row_y = y1 + 66
    for row_index, ((key, action), row_height) in enumerate(zip(rows, heights)):
        row_center = row_y + row_height / 2
        key_x, key_w, key_h = x1 + 18, 232, 44
        key_y = row_center - key_h / 2
        cv.rect(
            key_x,
            key_y,
            key_x + key_w,
            key_y + key_h,
            ORANGE,
            3.2,
            1.0,
            seed * 10 + row_index,
        )
        cv.text(key_x + key_w / 2, row_center, key, 22, ORANGE)
        first_line_y = row_center - (len(action) - 1) * 13.5
        for line_index, line in enumerate(action):
            cv.text(
                x1 + 268,
                first_line_y + line_index * 27,
                line,
                22,
                WHITE,
                bold=False,
                anchor="lm",
            )
        row_y += row_height
    return y2


def render_shortcuts():
    width, height = 2040, 1000
    cv = Canvas(width, height)
    header(
        cv,
        "shortcuts i use every day",
        "the small set of keys that keep the workbench out of your way",
        width,
    )

    columns = [
        [
            (
                "folder + editor",
                [
                    ("cmd+O", ["open folder"]),
                    ("cmd+shift+O", ["reopen last folder"]),
                    ("cmd+S", ["save active editor tab"]),
                    ("cmd+shift+V", ["toggle markdown preview", "for the active tab"]),
                ],
            ),
            (
                "find + replace",
                [
                    (
                        "cmd+F",
                        [
                            "find in the active editor file",
                            "shift+enter / enter step matches",
                            "esc closes",
                        ],
                    ),
                    (
                        "cmd+alt+F",
                        ["find and replace in the", "active editor file"],
                    ),
                ],
            ),
        ],
        [
            (
                "terminal",
                [
                    ("cmd+`", ["focus terminal"]),
                    (
                        "cmd+\\",
                        ["split the terminal into another", "side-by-side pane"],
                    ),
                    (
                        "cmd+K",
                        ["clear terminal viewport when", "not in a full-screen app"],
                    ),
                    (
                        "cmd+J",
                        [
                            "maximize or restore",
                            "terminal panel",
                            "(shows it first if hidden)",
                        ],
                    ),
                    ("cmd+shift+J", ["show or hide terminal panel"]),
                ],
            ),
            (
                "palette + settings",
                [
                    (
                        "cmd+shift+P",
                        [
                            "open command palette",
                            "(run Preferences: Color Theme",
                            "to switch themes)",
                        ],
                    ),
                    ("cmd+,", ["open workbench settings"]),
                ],
            ),
        ],
        [
            (
                "panels + layout",
                [
                    ("cmd+B", ["toggle explorer sidebar"]),
                    ("cmd+shift+B", ["toggle activity bar"]),
                    ("cmd+shift+S", ["toggle status bar"]),
                    ("cmd+shift+T", ["toggle title bar"]),
                ],
            ),
            (
                "floating windows",
                [
                    ("cmd+shift+D", ["dock active floating panel back"]),
                    (
                        "cmd+shift+left/right",
                        ["move active floating panel", "by 16px"],
                    ),
                    (
                        "cmd+shift+up/down",
                        ["resize active floating panel", "by 16px"],
                    ),
                ],
            ),
        ],
    ]

    frame_top, frame_bottom = 176, 950
    content_top, content_bottom = 194, 932
    gap = 38

    for column_index, groups in enumerate(columns):
        x1 = 28 + column_index * 668
        x2 = x1 + 648
        cv.dashed_rect(x1, frame_top, x2, frame_bottom, WHITE, 3.0, 1.2, column_index + 1)

        heights = [
            66 + sum(max(58, 16 + 27 * len(action)) for _, action in rows) + 14
            for _, rows in groups
        ]
        stack_height = sum(heights) + gap * (len(groups) - 1)
        y = content_top + (content_bottom - content_top - stack_height) / 2
        for group_index, ((title, rows), group_height) in enumerate(zip(groups, heights)):
            bottom = draw_shortcut_group(
                cv,
                x1 + 18,
                y,
                x2 - 18,
                title,
                rows,
                60 + column_index * 20 + group_index,
            )
            # Keep the stack anchored to the computed height even if rounding differs.
            y = bottom + gap

    out = ASSETS / "shortcuts.png"
    cv.save(out)
    print(f"wrote {out}")


# --------------------------------------------------------------------------
# performance notes
# --------------------------------------------------------------------------


def sketch_bar(cv, x1, y1, x2, y2, seed):
    cv.rect(x1, y1, x2, y2, BLUE, 3.8, 1.1, seed)
    if x2 - x1 < 18:
        cv.line((x1 + 5, y2 - 8), (x2 - 5, y1 + 8), BLUE, 2.8, 0.6, seed + 30)
        return
    x = x1 + 9
    index = 0
    while x < x2 - 8:
        top_x = min(x + 11, x2 - 5)
        cv.line((x, y2 - 8), (top_x, y1 + 8), BLUE, 2.8, 0.7, seed + 10 + index)
        x += 15
        index += 1


def rule_card(cv, x1, y1, x2, y2, title, metric, sub_lines, seed):
    cv.rect(x1, y1, x2, y2, BLUE, 4.4, 1.3, seed)
    cx = (x1 + x2) / 2
    cv.text(cx, y1 + 44, title, 26, BLUE)
    cv.text(cx, y1 + 116, metric, 48, ORANGE)
    if len(sub_lines) == 1:
        cv.text(cx, y1 + 184, sub_lines[0], 21, WHITE, bold=False)
    else:
        centered_lines(cv, cx, y1 + 170, sub_lines, 21, WHITE, 28)


def render_performance():
    width, height = 2040, 1120
    cv = Canvas(width, height)
    header(
        cv,
        "performance notes",
        "measured with the release build on apple silicon and trunk 0.22.2",
        width,
    )

    cv.dashed_rect(36, 176, 1010, 1070, WHITE, 3.0, 1.2, 1)
    cv.dashed_rect(1030, 176, width - 36, 1070, WHITE, 3.0, 1.2, 2)
    cv.text(66, 220, "bundle sizes", 32, ORANGE, anchor="lm")
    cv.text(1060, 220, "runtime rules", 32, ORANGE, anchor="lm")

    bars = [
        ("optimized wasm", 949, "about 949 kb"),
        ("xterm bridge bundle", 353, "about 353 kb"),
        ("wasm-bindgen loader", 48, "about 48 kb"),
        ("stylesheet", 28, "about 28 kb"),
    ]
    bar_x = 460
    max_bar_width = 360
    bar_height = 62
    row_centers = [352, 522, 692, 862]

    for index, (label, value, value_label) in enumerate(bars):
        cy = row_centers[index]
        cv.text(84, cy, label, 26, WHITE, bold=False, anchor="lm")
        cv.text(982, cy, value_label, 25, BLUE, anchor="rm")
        bar_width = max(24, value / 1000 * max_bar_width)
        sketch_bar(
            cv,
            bar_x,
            cy - bar_height / 2,
            bar_x + bar_width,
            cy + bar_height / 2,
            400 + index * 10,
        )

    axis_y = 948
    cv.line((bar_x, axis_y), (bar_x + max_bar_width + 8, axis_y), WHITE, 3.4, 1.0, 500)
    for tick, label in enumerate(["0", "250", "500", "750", "1000 kb"]):
        tx = bar_x + tick * max_bar_width / 4
        cv.line((tx, axis_y), (tx, axis_y + 12), WHITE, 3.0, 0.8, 510 + tick)
        cv.text(tx, axis_y + 34, label, 19, BLUE, bold=False)

    # Right column rule cards.
    left_x, right_x = 1056, 1528
    card_w = 450
    row_ys = [(258, 505), (523, 770), (788, 1035)]

    rule_card(
        cv,
        left_x,
        row_ys[0][0],
        left_x + card_w,
        row_ys[0][1],
        "tree page size",
        "500",
        ["entries per lazy page"],
        600,
    )
    rule_card(
        cv,
        right_x,
        row_ys[0][0],
        right_x + card_w,
        row_ys[0][1],
        "watcher debounce",
        "160 ms",
        ["waits for file events to settle"],
        602,
    )
    rule_card(
        cv,
        left_x,
        row_ys[1][0],
        left_x + card_w,
        row_ys[1][1],
        "pty output batching",
        "8 ms",
        ["or 256 kb", "at most one batch per window"],
        604,
    )
    rule_card(
        cv,
        right_x,
        row_ys[1][0],
        right_x + card_w,
        row_ys[1][1],
        "syntax coloring limit",
        "160 kb",
        ["larger files render", "without syntax coloring"],
        606,
    )
    rule_card(
        cv,
        left_x,
        row_ys[2][0],
        right_x + card_w,
        row_ys[2][1],
        "editable file limit",
        "2 MiB",
        ["files above this size are too large to edit"],
        608,
    )

    out = ASSETS / "performance-notes.png"
    cv.save(out)
    print(f"wrote {out}")


if __name__ == "__main__":
    ASSETS.mkdir(parents=True, exist_ok=True)
    render_features()
    render_backend_commands()
    render_workflow()
    render_shortcuts()
    render_performance()

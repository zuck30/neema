#!/usr/bin/env python3
"""Bundle the coding-fonts collection into the webview.

Scans crates/ui/fonts/coding-fonts, picks one regular face per family,
converts it to woff2 under crates/ui/coding-fonts, and regenerates:

  crates/ui/coding-fonts/coding-fonts.css   @font-face rules
  crates/ui/src/fonts.rs                   CODING_FONTS used by the settings selects

Run from the repository root: python3 scripts/build-coding-fonts.py
"""

import os
import re
import sys

from fontTools.ttLib import TTFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
COLLECTION = os.path.join(ROOT, "crates", "ui", "fonts", "coding-fonts")
OUTPUT_DIR = os.path.join(ROOT, "crates", "ui", "coding-fonts")
CSS_PATH = os.path.join(OUTPUT_DIR, "coding-fonts.css")
RUST_PATH = os.path.join(ROOT, "crates", "ui", "src", "fonts.rs")

FONT_EXTENSIONS = {".ttf", ".otf", ".woff", ".woff2"}
MAX_DEPTH = 4

# Extra faces worth keeping from a collection that bundles a whole family.
EXTRA_FACES = [
    ("Ubuntu", os.path.join("ubuntu-font-family-0.80", "Ubuntu-R.ttf")),
    ("Ubuntu Mono", os.path.join("ubuntu-font-family-0.80", "UbuntuMono-R.ttf")),
]

STYLE_SUFFIX = re.compile(
    r"\s+(regular|normal|book|roman|bold|italic|oblique|thin|light|medium|"
    r"semibold|extrabold|black|heavy)$",
    re.IGNORECASE,
)


def collection_entries():
    """Top-level families in the collection, ignoring duplicates and archives."""
    for name in sorted(os.listdir(COLLECTION)):
        if name.startswith(".") or name.endswith(".zip") or "(1)" in name:
            continue
        path = os.path.join(COLLECTION, name)
        if os.path.isdir(path):
            yield name, path
        elif os.path.splitext(name)[1].lower() in FONT_EXTENSIONS:
            yield name, path


def font_files(directory):
    for base, dirs, names in os.walk(directory):
        if base.count(os.sep) - directory.count(os.sep) >= MAX_DEPTH:
            dirs[:] = []
        dirs[:] = [name for name in dirs if not name.startswith(".")]
        for name in names:
            if os.path.splitext(name)[1].lower() in FONT_EXTENSIONS:
                yield os.path.join(base, name)


def read_face(path):
    """Family name plus weight/style metadata used to pick the regular face."""
    font = TTFont(path, fontNumber=0, lazy=True)
    try:
        family = font["name"].getDebugName(16) or font["name"].getDebugName(1)
        weight = 400
        width = 5
        italic = False
        if "OS/2" in font:
            os2 = font["OS/2"]
            weight = getattr(os2, "usWeightClass", 400)
            width = getattr(os2, "usWidthClass", 5)
            italic = bool(getattr(os2, "fsSelection", 0) & 1)
        elif "head" in font:
            italic = bool(font["head"].macStyle & 2)
        if not 100 <= weight <= 1000:
            weight = 400
        if not 1 <= width <= 9:
            width = 5
        return family, weight, width, italic
    finally:
        font.close()


def clean_family(family, fallback):
    family = (family or fallback).strip()
    family = re.sub(r"\s+", " ", family)
    family = STYLE_SUFFIX.sub("", family).strip()
    # Keep names usable in unquoted CSS font-family values.
    family = re.sub(r"[^A-Za-z0-9 _-]", " ", family)
    family = re.sub(r"\s+", " ", family).strip()
    if not family or not family[0].isalpha():
        family = re.sub(r"^[^A-Za-z]+", "", fallback) or "Coding Font"
    return family


def filename_penalty(path):
    """Style words in the file name are more reliable than the name table."""
    name = os.path.basename(path).lower()
    penalty = 0
    if not re.search(r"regular|[-_ ]rg[ ._-]|rg\.", name):
        penalty += 10
    if re.search(r"italic|oblique|slant", name):
        penalty += 100
    if re.search(r"bold|black|heavy", name):
        penalty += 50
    if re.search(r"thin|light|medium|semibold|extrabold", name):
        penalty += 40
    if re.search(r"expanded|condensed", name):
        penalty += 20
    return penalty


def pick_face(paths):
    best = None
    for path in paths:
        try:
            family, weight, width, italic = read_face(path)
        except Exception as error:  # noqa: BLE001 - skip unreadable fonts
            print(f"skipping {path}: {error}", file=sys.stderr)
            continue
        score = (
            filename_penalty(path),
            abs(weight - 400),
            100 if italic else 0,
            50 if width != 5 else 0,
            os.path.getsize(path),
        )
        if best is None or score < best[0]:
            best = (score, path, family)
    return best


def slugify(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def rust_string(value):
    escaped = value.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def main():
    faces = {}
    for entry, path in collection_entries():
        paths = list(font_files(path)) if os.path.isdir(path) else [path]
        picked = pick_face(paths)
        if picked is None:
            continue
        _, source, family = picked
        family = clean_family(family, os.path.splitext(os.path.basename(source))[0])
        faces.setdefault(family, source)

    for family, relative in EXTRA_FACES:
        path = os.path.join(COLLECTION, relative)
        if os.path.isfile(path):
            faces.setdefault(family, path)

    os.makedirs(OUTPUT_DIR, exist_ok=True)
    for name in os.listdir(OUTPUT_DIR):
        if name.endswith(".woff2"):
            os.remove(os.path.join(OUTPUT_DIR, name))

    css = [
        "/* Generated by scripts/build-coding-fonts.py. Do not edit by hand. */",
        "",
    ]
    rust = [
        "// Generated by scripts/build-coding-fonts.py. Do not edit by hand.",
        "",
        "/// Font families bundled from the coding-fonts collection.",
        "pub const CODING_FONTS: &[&str] = &[",
    ]
    for family in sorted(faces):
        source = faces[family]
        slug = slugify(family)
        output = os.path.join(OUTPUT_DIR, f"{slug}.woff2")
        font = TTFont(source, fontNumber=0)
        try:
            font.flavor = "woff2"
            font.save(output)
        finally:
            font.close()
        css.extend(
            [
                "@font-face {",
                f'  font-family: "{family}";',
                "  font-style: normal;",
                "  font-weight: 400;",
                "  font-display: swap;",
                f'  src: url("/coding-fonts/{slug}.woff2") format("woff2");',
                "}",
                "",
            ]
        )
        rust.append(f"    {rust_string(family)},")
        print(f"{family:34} {os.path.getsize(output) // 1024:5}K  {slug}.woff2")
    rust.extend(["];", ""])

    with open(CSS_PATH, "w", encoding="utf-8") as handle:
        handle.write("\n".join(css))
    with open(RUST_PATH, "w", encoding="utf-8") as handle:
        handle.write("\n".join(rust))
    print(f"\n{len(faces)} fonts bundled")


if __name__ == "__main__":
    main()

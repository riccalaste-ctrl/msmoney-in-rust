# -*- coding: utf-8 -*-
"""Corregge i warning di inferenza numerica usando le posizioni di rustc."""
import io
import re
import subprocess
import sys

CARGO = ["rustup", "run", "stable-x86_64-pc-windows-gnu", "cargo", "check", "--message-format", "short"]


def run():
    out = subprocess.run(CARGO, capture_output=True, text=True, encoding="utf-8", errors="replace")
    return out.stdout + out.stderr


def load(path):
    with io.open(path, encoding="utf-8", newline="") as f:
        return f.read()


def save(path, text):
    with io.open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text)


def fix_fallbacks(text):
    pat = re.compile(r"^(src[^:]+):(\d+):(\d+): warning: falling back to `(f32|f64)`.*help: explicitly specify the type as `([^`]+)`")
    edits = {}
    for line in text.splitlines():
        m = pat.match(line)
        if not m:
            continue
        path, ln, col, _, repl = m.group(1), int(m.group(2)), int(m.group(3)), m.group(4), m.group(5)
        edits.setdefault(path.replace("\\", "/"), []).append((ln, col, repl))
    changed = 0
    for path, items in edits.items():
        raw = load(path)
        # posizioni calcolate su righe/colonne 1-based dei file originali
        lines = raw.splitlines(keepends=True)
        offsets = []
        acc = 0
        for line in lines:
            offsets.append(acc)
            acc += len(line)
        for ln, col, repl in sorted(items, reverse=True):
            start = offsets[ln - 1] + col - 1
            m = re.match(r"\d+(?:\.\d+)?(?:[eE][+-]?\d+)?", raw[start:])
            if not m:
                print("nessun numero in", path, ln, col)
                continue
            raw = raw[:start] + repl + raw[start + m.end():]
            changed += 1
        save(path, raw)
    return changed


for round_no in range(1, 6):
    text = run()
    n = fix_fallbacks(text)
    print("giro", round_no, "correzioni", n)
    if n == 0:
        break

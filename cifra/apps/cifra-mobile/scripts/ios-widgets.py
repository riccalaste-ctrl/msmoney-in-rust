#!/usr/bin/env python3
"""Aggiunge l'estensione WidgetKit al progetto iOS generato da Tauri.

`tauri ios init` ricrea `src-tauri/gen/apple/project.yml`. Questo script,
eseguito subito dopo, aggiunge:

- il target `CifraWidgets` (app-extension, iOS 17) con i sorgenti Swift;
- l'embed nel target applicazione, così l'appex finisce in `PlugIns/`;
- il gruppo `group.it.cifra.mobile` nelle entitlement di app ed estensione;
- il ponte Swift che dà al core Rust il percorso del gruppo e la funzione
  per ricaricare le timeline.

Poi si rigenera il progetto con `xcodegen generate`.
"""

from __future__ import annotations

import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GEN = ROOT / "src-tauri" / "gen" / "apple"
SPEC = GEN / "project.yml"
SOURCES = ROOT / "widgets" / "ios" / "CifraWidgets"
BRIDGE = ROOT / "widgets" / "ios" / "app" / "WidgetBridge.swift"
BRIDGE_M = ROOT / "widgets" / "ios" / "app" / "WidgetBridge.m"
GROUP = "group.it.cifra.mobile"


def target_blocks(lines: list[str]) -> list[tuple[str, int, int]]:
    """Restituisce (nome, inizio, fine) dei target sotto `targets:`."""
    start = None
    for index, line in enumerate(lines):
        if re.match(r"^targets:\s*$", line):
            start = index
            break
    if start is None:
        raise SystemExit("project.yml senza sezione targets:")

    blocks: list[tuple[str, int, int]] = []
    current: tuple[str, int] | None = None
    for index in range(start + 1, len(lines)):
        line = lines[index]
        if line.strip() and not line.startswith((" ", "#")):
            break
        match = re.match(r"^  ([A-Za-z0-9_.-]+):\s*$", line)
        if match:
            if current is not None:
                blocks.append((current[0], current[1], index))
            current = (match.group(1), index)
    if current is not None:
        blocks.append((current[0], current[1], len(lines)))
    return blocks


def app_target(lines: list[str], blocks: list[tuple[str, int, int]]) -> tuple[str, int, int]:
    for name, start, end in blocks:
        body = lines[start:end]
        if any(re.match(r"^\s{4}type:\s*application\s*$", line) for line in body):
            return name, start, end
    raise SystemExit("nessun target application in project.yml")


def add_app_group(lines: list[str], start: int, end: int) -> None:
    body = lines[start:end]
    if any(re.match(r"^\s{4}entitlements:\s*", line) for line in body):
        print("entitlements già presenti: il gruppo va aggiunto a mano")
        return
    insert = [
        "    entitlements:",
        "      path: Cifra.entitlements",
        "      properties:",
        "        com.apple.security.application-groups:",
        f"          - {GROUP}",
    ]
    # Dopo le settings del target, prima della fine del blocco.
    at = end
    for index in range(start, end):
        if re.match(r"^\s{2}[A-Za-z]", lines[index]) and index != start:
            at = index
            break
    lines[at:at] = insert


def add_dependency(lines: list[str], start: int, end: int) -> None:
    body = lines[start:end]
    for index in range(start, end):
        if re.match(r"^\s{4}dependencies:\s*\[\]\s*$", lines[index]):
            lines[index:index + 1] = [
                "    dependencies:",
                "      - target: CifraWidgets",
                "        embed: true",
            ]
            return
        if re.match(r"^\s{4}dependencies:\s*$", lines[index]):
            at = index + 1
            while at < end and (lines[at].startswith("      ") or not lines[at].strip()):
                at += 1
            lines[at:at] = [
                "      - target: CifraWidgets",
                "        embed: true",
            ]
            return
    # Nessuna dipendenza: la aggiungo subito dopo il nome del target.
    lines[start + 1:start + 1] = [
        "    dependencies:",
        "      - target: CifraWidgets",
        "        embed: true",
    ]


def widget_block() -> list[str]:
    return [
        "  CifraWidgets:",
        "    type: app-extension",
        "    platform: iOS",
        '    deploymentTarget: "17.0"',
        "    sources:",
        "      - path: CifraWidgets",
        "    info:",
        "      path: CifraWidgets/Info.plist",
        "      properties:",
        "        CFBundleDisplayName: Cifra",
        "        NSExtension:",
        "          NSExtensionPointIdentifier: com.apple.widgetkit-extension",
        "    entitlements:",
        "      path: CifraWidgets/CifraWidgets.entitlements",
        "      properties:",
        "        com.apple.security.application-groups:",
        f"          - {GROUP}",
        "    settings:",
        "      base:",
        "        PRODUCT_BUNDLE_IDENTIFIER: it.cifra.mobile.widgets",
        "        PRODUCT_NAME: CifraWidgets",
        "        SKIP_INSTALL: YES",
        "        APPLICATION_EXTENSION_API_ONLY: YES",
        "        GENERATE_INFOPLIST_FILE: NO",
        '        SWIFT_VERSION: "5.0"',
        '        TARGETED_DEVICE_FAMILY: "1,2"',
        '        MARKETING_VERSION: "1.0"',
        '        CURRENT_PROJECT_VERSION: "1"',
        '        LD_RUNPATH_SEARCH_PATHS: "$(inherited) @executable_path/Frameworks @executable_path/../../Frameworks"',
    ]


def main() -> int:
    if not SPEC.is_file():
        raise SystemExit(f"manca {SPEC}: esegui prima `tauri ios init`")
    if not SOURCES.is_dir():
        raise SystemExit(f"mancano i sorgenti {SOURCES}")

    text = SPEC.read_text(encoding="utf-8")
    lines = text.splitlines()

    # Il target applicazione ora compila anche WidgetBridge.swift: serve una
    # versione di Swift esplicita a livello di progetto.
    if not any(re.match(r"^settings:\s*$", line) for line in lines):
        at = next(
            (index for index, line in enumerate(lines) if re.match(r"^targets:\s*$", line)),
            None,
        )
        if at is None:
            raise SystemExit("project.yml senza sezione targets:")
        lines[at:at] = ["settings:", "  base:", '    SWIFT_VERSION: "5.0"', ""]

    blocks = target_blocks(lines)
    name, start, end = app_target(lines, blocks)
    print(f"target applicazione: {name}")

    add_dependency(lines, start, end)
    # I limiti sono cambiati dopo l'inserimento della dipendenza.
    blocks = target_blocks(lines)
    name, start, end = app_target(lines, blocks)
    add_app_group(lines, start, end)

    blocks = target_blocks(lines)
    if not any(block[0] == "CifraWidgets" for block in blocks):
        lines.extend(widget_block())

    SPEC.write_text("\n".join(lines) + "\n", encoding="utf-8")

    target = GEN / "CifraWidgets"
    shutil.rmtree(target, ignore_errors=True)
    shutil.copytree(SOURCES, target)
    bridge_dir = GEN / "Sources"
    bridge_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(BRIDGE, bridge_dir / "WidgetBridge.swift")
    shutil.copy2(BRIDGE_M, bridge_dir / "WidgetBridge.m")
    print(f"widget pronti in {target}; ponte in {bridge_dir}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

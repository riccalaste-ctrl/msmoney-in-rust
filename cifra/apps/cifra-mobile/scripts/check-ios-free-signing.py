#!/usr/bin/env python3
"""Guardia: la IPA iOS deve installarsi con un Apple ID gratuito.

Un Apple ID gratuito (profilo "personal team", quello che usa Sideloadly) non
supporta l'App Group ne' altre capability. Se il progetto o la .ipa chiedono
una capability fuori dal profilo, la firma o l'installazione si fermano con un
errore poco chiaro ("MissingBundleExecutable", "doesn't include the
entitlement..."). Questo script controlla i due punti che dipendono solo dagli
artefatti di build:

  python3 scripts/check-ios-free-signing.py            # sorgenti del progetto
  python3 scripts/check-ios-free-signing.py --ipa FILE # payload della .ipa

Esce con 1 e stampa "ERRORE:" se trova un problema.
"""

from __future__ import annotations

import argparse
import plistlib
import re
import struct
import sys
import zipfile
from pathlib import Path

# Testi che indicano una capability non disponibile con un profilo gratuito.
# Cercati solo nei file che finiscono nel progetto Xcode: i .md sono esclusi
# perche' la documentazione deve poterli nominare.
FORBIDDEN = [
    "application-groups",
    "keychain-access-groups",
    "aps-environment",
    "com.apple.developer.",
    "CODE_SIGN_ENTITLEMENTS",
]
SCANNED_SUFFIXES = {
    ".plist",
    ".entitlements",
    ".pbxproj",
    ".xcconfig",
    ".rb",
    ".m",
    ".mm",
    ".swift",
    ".yml",
    ".yaml",
    ".json",
}
SKIP_DIRS = {"node_modules", "dist", "target", "build", "__pycache__"}


def is_generated(path: Path) -> bool:
    """Il progetto iOS lo crea `tauri ios init`: non e' un sorgente del repo."""
    return "gen/apple" in path.as_posix()

MACHO_MAGICS = {
    0xFEEDFACE,
    0xFEEDFACF,
    0xCEFAEDFE,
    0xCFFAEDFE,
    0xCAFEBABE,
    0xBEBAFECA,
}

TEXT_SUFFIXES = {
    ".plist",
    ".entitlements",
    ".swift",
    ".m",
    ".rb",
    ".yml",
    ".yaml",
    ".json",
    ".md",
    ".kt",
    ".rs",
    ".ts",
    ".tsx",
}

errors: list[str] = []
checks: list[str] = []


def ok(text: str) -> None:
    checks.append(text)
    print(f"  ok   {text}")


def fail(text: str) -> None:
    errors.append(text)
    print(f"  FAIL {text}")


# --------------------------------------------------------------------------
# Sorgenti
# --------------------------------------------------------------------------


def scan_sources(root: Path) -> None:
    print(f"Sorgenti: {root}")
    entitlements = [
        path for path in sorted(root.rglob("*.entitlements")) if not is_generated(path)
    ]
    if entitlements:
        for path in entitlements:
            fail(f"file di entitlement non ammesso: {path.relative_to(root)}")
    else:
        ok("nessun file .entitlements versionato nel progetto mobile")

    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        relative = path.relative_to(root)
        if any(part in SKIP_DIRS for part in relative.parts) or is_generated(relative):
            continue
        if path.suffix.lower() not in SCANNED_SUFFIXES:
            continue
        if path.resolve() == Path(__file__).resolve():
            continue
        try:
            text = path.read_text(encoding="utf-8", errors="replace")
        except OSError as error:
            print(f"  warn lettura fallita {relative}: {error}")
            continue
        for needle in FORBIDDEN:
            if needle in text:
                fail(f"{relative}: contiene `{needle}`")


def scan_plists(root: Path) -> None:
    """Ogni Info.plist raggiungibile deve dichiarare l'eseguibile."""
    for path in sorted(root.rglob("Info.plist")):
        relative = path.relative_to(root)
        if any(part in SKIP_DIRS for part in relative.parts) or is_generated(relative):
            continue
        try:
            data = plistlib.loads(path.read_bytes())
        except Exception as error:  # noqa: BLE001 - il dettaglio basta cosi'
            fail(f"{path.relative_to(root)}: plist illeggibile ({error})")
            continue
        executable = data.get("CFBundleExecutable")
        if not executable or "$(" in str(executable):
            fail(f"{path.relative_to(root)}: CFBundleExecutable assente o non risolto")
    if not errors:
        ok("tutti gli Info.plist del progetto dichiarano il loro eseguibile")


# --------------------------------------------------------------------------
# Payload della .ipa
# --------------------------------------------------------------------------


def is_macho(blob: bytes) -> bool:
    if len(blob) < 4:
        return False
    return struct.unpack(">I", blob[:4])[0] in MACHO_MAGICS


def load_plist(zip_file: zipfile.ZipFile, name: str) -> dict:
    return plistlib.loads(zip_file.read(name))


def check_bundle(zip_file: zipfile.ZipFile, bundle: str) -> dict:
    """Controlla un bundle annidato: Info.plist, eseguibile, Mach-O."""
    info_name = f"{bundle}Info.plist" if bundle.endswith("/") else f"{bundle}/Info.plist"
    info = load_plist(zip_file, info_name)
    label = bundle.rstrip("/")
    executable = info.get("CFBundleExecutable")
    if not executable:
        fail(f"{label}: CFBundleExecutable assente")
    else:
        path = f"{label}/{executable}"
        try:
            blob = zip_file.read(path)
        except KeyError:
            fail(f"{label}: binario `{executable}` assente")
        else:
            if is_macho(blob):
                ok(f"{label}: eseguibile `{executable}` ({len(blob)} byte, Mach-O)")
            else:
                fail(f"{label}: `{executable}` non e' un Mach-O")
    if not info.get("CFBundleIdentifier"):
        fail(f"{label}: CFBundleIdentifier assente")
    return info


def scan_payload(ipa: Path) -> None:
    print(f"IPA: {ipa}")
    if not ipa.is_file() or ipa.stat().st_size == 0:
        fail("file IPA assente o vuoto")
        return
    with zipfile.ZipFile(ipa) as zip_file:
        names = zip_file.namelist()
        apps = sorted(
            {
                name.split("/")[1]
                for name in names
                if name.startswith("Payload/") and name.count("/") >= 1
            }
        )
        apps = [app for app in apps if app.endswith(".app")]
        if len(apps) != 1:
            fail(f"Payload deve contenere una sola .app, ne ho trovate {len(apps)}: {apps}")
            return
        app = f"Payload/{apps[0]}"

        uploaded = [name for name in names if name.endswith(".entitlements")]
        if uploaded:
            fail(f"la IPA contiene file di entitlement: {uploaded}")
        else:
            ok("nessun file .entitlements nella IPA")

        app_info = check_bundle(zip_file, app)
        app_id = str(app_info.get("CFBundleIdentifier", ""))
        app_version = str(app_info.get("CFBundleShortVersionString", ""))
        app_build = str(app_info.get("CFBundleVersion", ""))
        app_min = str(app_info.get("MinimumOSVersion", ""))
        if app_id:
            ok(f"app: bundle id {app_id}, versione {app_version} ({app_build}), iOS {app_min}")
        if app_info.get("CFBundlePackageType") != "APPL":
            fail("app: CFBundlePackageType diverso da APPL")

        # Solo bundle veri: .appex, .framework, .xpc. Le cartelle come
        # .storyboardc hanno un Info.plist ma non sono bundle firmabili.
        nested = sorted(
            {
                name.rsplit("/Info.plist", 1)[0]
                for name in names
                if name.startswith(f"{app}/")
                and name.endswith("/Info.plist")
                and name.rsplit("/Info.plist", 1)[0].rsplit("/", 1)[-1].endswith(
                    (".appex", ".framework", ".xpc")
                )
            }
        )
        if not nested:
            fail("la IPA non contiene bundle annidati (manca il widget?)")
        for bundle in nested:
            info = check_bundle(zip_file, bundle)
            label = bundle.rsplit("/", 1)[-1]
            bundle_id = str(info.get("CFBundleIdentifier", ""))
            if not bundle_id.startswith(app_id + "."):
                fail(f"{label}: bundle id `{bundle_id}` non e' figlio di `{app_id}`")
            else:
                ok(f"{label}: bundle id coerente ({bundle_id})")
            for key, expected in (
                ("CFBundleShortVersionString", app_version),
                ("CFBundleVersion", app_build),
                ("MinimumOSVersion", app_min),
            ):
                value = str(info.get(key, ""))
                if value != expected:
                    fail(f"{label}: {key} `{value}` diverso dall'app `{expected}`")
                else:
                    ok(f"{label}: {key} allineato ({value})")
            if label.endswith(".appex"):
                extension_point = (info.get("NSExtension") or {}).get(
                    "NSExtensionPointIdentifier"
                )
                if extension_point != "com.apple.widgetkit-extension":
                    fail(f"{label}: NSExtensionPointIdentifier `{extension_point}`")
                else:
                    ok(f"{label}: WidgetKit dichiarato")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ipa", type=Path, help="IPA da controllare")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path("."),
        help="cartella dell'app mobile (default: cartella corrente)",
    )
    args = parser.parse_args()

    if args.ipa is None:
        scan_sources(args.root.resolve())
        scan_plists(args.root.resolve())
    else:
        scan_payload(args.ipa.resolve())

    print()
    if errors:
        for error in errors:
            print(f"ERRORE: {error}")
        print(f"{len(errors)} problemi: la firma gratuita non e' garantita.")
        return 1
    print(f"{len(checks)} controlli superati.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

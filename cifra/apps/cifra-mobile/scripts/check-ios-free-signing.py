#!/usr/bin/env python3
"""Guardia: la IPA iOS deve installarsi su un iPhone reale con un Apple ID
gratuito (Sideloadly).

Due modi:

  python3 scripts/check-ios-free-signing.py             # sorgenti del progetto
  python3 scripts/check-ios-free-signing.py --ipa FILE  # payload della .ipa

Un Apple ID gratuito non porta App Group ne' altre capability: un entitlement
fuori profilo blocca la firma o l'installazione. Oltre a questo la guardia
controlla cio' che iOS verifica al momento dell'installazione e che si vede
dai soli artefatti di build:

  * ogni eseguibile ha una slice arm64 da dispositivo e dichiara il platform
    iOS (non il simulatore);
  * i framework/dylib incorporati esistono, sono Mach-O, hanno la stessa
    architettura e un percorso caricabile;
  * Info.plist di app e appex hanno le chiavi richieste, con valori coerenti
    fra i due bundle;
  * non ci sono entitlement, ne' `embedded.mobileprovision`, che
    entrerebbero in conflitto con la firma di Sideloadly;
  * l'app ha icona e chiavi di lancio.

Esce con 1 e stampa "ERRORE:" se trova un problema.
"""

from __future__ import annotations

import argparse
import plistlib
import struct
import sys
import zipfile
from pathlib import Path

# Capability non disponibili con un profilo gratuito. Cercate solo nei file
# che finiscono nel progetto Xcode: la documentazione deve poterle nominare.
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

CPU_ARM64 = 0x0100000C
CPU_ARM64E = 0x01000002
CPU_X86_64 = 0x01000007
PLATFORM_IOS = 2
PLATFORM_NAMES = {1: "macOS", 2: "iOS", 3: "tvOS", 4: "watchOS", 6: "visionOS", 7: "iOS-simulator"}

BUNDLE_SUFFIXES = (".appex", ".framework", ".xpc")
MIN_IOS = "15.0"

errors: list[str] = []
checks: list[str] = []


def ok(text: str) -> None:
    checks.append(text)
    print(f"  ok   {text}")


def fail(text: str) -> None:
    errors.append(text)
    print(f"  FAIL {text}")


def is_generated(path: Path) -> bool:
    """Il progetto iOS lo crea `tauri ios init`: non e' un sorgente del repo."""
    return "gen/apple" in path.as_posix()


# --------------------------------------------------------------------------
# Mach-O
# --------------------------------------------------------------------------


def _parse_thin(blob: bytes, cpu_hint: int | None) -> dict:
    magic = blob[:4]
    if magic == b"\xcf\xfa\xed\xfe":
        pass
    elif magic == b"\xce\xfa\xed\xfe":
        pass
    else:
        return {"error": f"magic sconosciuto {magic.hex()}"}

    (cputype, cpusub, _filetype, ncmds, _sizeofcmds, _flags) = struct.unpack(
        "<iiIIII", blob[4:28]
    )
    info = {
        "cputype": cpu_hint if cpu_hint is not None else (cputype & 0xFFFFFFFF),
        "cpusubtype": cpusub & 0xFFFFFFFF,
        "platform": None,
        "minos": None,
        "dylibs": [],
        "rpaths": [],
    }
    offset = 32
    for _ in range(ncmds):
        cmd, size = struct.unpack("<II", blob[offset : offset + 8])
        body = blob[offset : offset + size]
        if cmd == 0x32:  # LC_BUILD_VERSION
            platform, minos = struct.unpack("<II", body[8:16])
            info["platform"] = platform
            info["minos"] = f"{minos >> 16}.{(minos >> 8) & 0xFF}"
        elif cmd == 0x24:  # LC_VERSION_MIN_IPHONEOS
            version = struct.unpack("<I", body[8:12])[0]
            info["platform"] = PLATFORM_IOS
            info["minos"] = f"{version >> 16}.{(version >> 8) & 0xFF}"
        elif cmd == 0x1C:  # LC_RPATH
            info["rpaths"].append(body[12:].split(b"\x00")[0].decode("utf-8", "replace"))
        elif cmd in (0x0C, 0x8000001F):  # LC_LOAD_DYLIB / weak
            info["dylibs"].append(body[24:].split(b"\x00")[0].decode("utf-8", "replace"))
        offset += size
    return info


def macho(blob: bytes) -> dict:
    """Eseguibile thin o fat: elenco delle slice con platform e dipendenze."""
    if len(blob) < 8:
        return {"slices": [], "error": "file troppo corto"}
    if blob[:4] in (b"\xca\xfe\xba\xbe", b"\xca\xfe\xba\xbf"):
        count = struct.unpack(">I", blob[4:8])[0]
        slices = []
        for index in range(count):
            cputype, cpusub, offset, size, _align = struct.unpack(
                ">iiIII", blob[8 + index * 20 : 28 + index * 20]
            )
            slices.append(_parse_thin(blob[offset : offset + size], cputype & 0xFFFFFFFF))
        return {"slices": slices}
    return {"slices": [_parse_thin(blob, None)]}


def describe_cpu(cpu: int) -> str:
    if cpu == CPU_ARM64:
        return "arm64"
    if cpu == CPU_ARM64E:
        return "arm64e"
    if cpu == CPU_X86_64:
        return "x86_64"
    return hex(cpu)


def check_executable(label: str, blob: bytes, min_os: str) -> dict | None:
    """Slice arm64 da dispositivo, platform iOS, minos coerente col plist."""
    parsed = macho(blob)
    if parsed.get("error") or not parsed["slices"]:
        fail(f"{label}: non e' un Mach-O ({parsed.get('error')})")
        return None
    usable = []
    for index, slice_info in enumerate(parsed["slices"]):
        name = f"{label}[slice {index}]"
        if slice_info.get("error"):
            fail(f"{name}: {slice_info['error']}")
            continue
        cpu = slice_info["cputype"]
        if cpu not in (CPU_ARM64, CPU_ARM64E):
            fail(f"{name}: architettura {describe_cpu(cpu)}, serve arm64 da dispositivo")
            continue
        platform = slice_info["platform"]
        if platform != PLATFORM_IOS:
            fail(
                f"{name}: platform {PLATFORM_NAMES.get(platform, platform)}, serve iOS"
            )
            continue
        minos = slice_info.get("minos") or ""
        if minos != min_os:
            fail(f"{name}: minos {minos} diverso da MinimumOSVersion {min_os}")
            continue
        usable.append(slice_info)
    if usable:
        ok(
            f"{label}: {describe_cpu(usable[0]['cputype'])} da dispositivo, "
            f"iOS {usable[0]['minos']}, {len(blob)} byte"
        )
    return usable[0] if usable else None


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
            fail(f"{relative}: plist illeggibile ({error})")
            continue
        executable = data.get("CFBundleExecutable")
        if not executable or "$(" in str(executable):
            fail(f"{relative}: CFBundleExecutable assente o non risolto")
    if not errors:
        ok("tutti gli Info.plist del progetto dichiarano il loro eseguibile")


# --------------------------------------------------------------------------
# Payload della .ipa
# --------------------------------------------------------------------------


def read(zip_file: zipfile.ZipFile, name: str, label: str) -> bytes | None:
    try:
        return zip_file.read(name)
    except KeyError:
        fail(f"{label}: file `{name}` assente")
        return None


def check_keys(label: str, info: dict, required: dict[str, object]) -> None:
    for key, expected in required.items():
        if key not in info:
            fail(f"{label}: manca {key}")
            continue
        value = info[key]
        if expected is not None and value != expected:
            fail(f"{label}: {key} = {value!r}, atteso {expected!r}")
        else:
            ok(f"{label}: {key} presente")


def check_icons(zip_file: zipfile.ZipFile, app: str, info: dict) -> None:
    name = info.get("CFBundleIconName")
    if name and f"{app}/Assets.car" in zip_file.namelist():
        ok(f"icona: CFBundleIconName {name} con Assets.car")
        return
    icons = info.get("CFBundleIcons") or {}
    primary = (icons.get("CFBundlePrimaryIcon") or {}) if isinstance(icons, dict) else {}
    files = primary.get("CFBundleIconFiles") or []
    found = [
        candidate
        for candidate in zip_file.namelist()
        if candidate.startswith(f"{app}/")
        and Path(candidate).name.startswith(tuple(files) or ("AppIcon",))
        and candidate.endswith(".png")
    ]
    if found:
        ok(f"icona: {len(found)} file (es. {Path(found[0]).name})")
    else:
        fail(f"{label_of(app)}: nessuna icona trovata (CFBundleIcons/CFBundleIconName)")


def label_of(bundle: str) -> str:
    return bundle.rsplit("/", 1)[-1]


def check_frameworks(zip_file: zipfile.ZipFile, app: str, names: list[str]) -> None:
    """Framework/dylib incorporati: presenti, Mach-O, stessa architettura."""
    embedded = [
        name
        for name in names
        if name.startswith(f"{app}/Frameworks/") and name.count("/") >= 3
    ]
    if not embedded:
        ok("nessun framework incorporato (binario statico): cartella Frameworks non serve")
        return
    seen = set()
    for name in embedded:
        parts = name.split("/")
        if len(parts) < 5:
            continue
        bundle = "/".join(parts[:4])
        if bundle in seen:
            continue
        seen.add(bundle)
        if parts[3].endswith(".framework"):
            binary = f"{bundle}/{parts[3][: -len('.framework')]}"
            if binary not in names:
                fail(f"{label_of(bundle)}: eseguibile del framework assente")
                continue
        elif parts[3].endswith(".dylib"):
            binary = bundle
        else:
            continue
        blob = read(zip_file, binary, label_of(bundle))
        if blob is None:
            continue
        check_executable(label_of(bundle), blob, MIN_IOS)


def check_load_paths(label: str, info: dict | None, names: set[str], app: str) -> None:
    """Ogni dipendenza @rpath/@executable_path deve esistere nel bundle."""
    if info is None:
        return
    for path in info.get("dylibs", []):
        if path.startswith("/System/") or path.startswith("/usr/lib/"):
            continue
        if path.startswith("@executable_path/"):
            candidate = f"{app}/{path.split('/', 1)[1]}"
        elif path.startswith("@rpath/"):
            tail = path.split("/", 1)[1]
            candidate = f"{app}/Frameworks/{tail}"
            if candidate not in names:
                base = tail.split("/", 1)[0]
                candidate = f"{app}/Frameworks/{base}/{base}"
        else:
            candidate = path.lstrip("/")
        if candidate in names:
            ok(f"{label}: dipendenza `{path}` presente nel bundle")
        else:
            fail(f"{label}: dipendenza `{path}` non risolvibile nel bundle")


def scan_payload(ipa: Path, expected_id: str | None = None) -> None:
    print(f"IPA: {ipa}")
    if not ipa.is_file() or ipa.stat().st_size == 0:
        fail("file IPA assente o vuoto")
        return
    with zipfile.ZipFile(ipa) as zip_file:
        names = zip_file.namelist()
        name_set = set(names)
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

        for bad in names:
            if bad.endswith(".entitlements"):
                fail(f"la IPA contiene un file di entitlement: {bad}")
            if Path(bad).name == "embedded.mobileprovision":
                fail(f"la IPA contiene un provisioning profile: {bad}")
        if not any(name.endswith(".entitlements") for name in names):
            ok("nessun file .entitlements nella IPA")
        if not any(Path(name).name == "embedded.mobileprovision" for name in names):
            ok("nessun embedded.mobileprovision (lo mette Sideloadly)")

        app_info = plistlib.loads(read(zip_file, f"{app}/Info.plist", "Cifra.app") or b"")
        app_id = str(app_info.get("CFBundleIdentifier", ""))
        app_version = str(app_info.get("CFBundleShortVersionString", ""))
        app_build = str(app_info.get("CFBundleVersion", ""))
        app_min = str(app_info.get("MinimumOSVersion", ""))
        if app_min != MIN_IOS:
            fail(f"Cifra.app: MinimumOSVersion {app_min}, atteso {MIN_IOS}")
        if not app_id:
            fail("Cifra.app: CFBundleIdentifier assente")
        elif expected_id and app_id != expected_id:
            fail(f"Cifra.app: bundle id {app_id}, atteso {expected_id}")
        elif expected_id:
            ok(f"Cifra.app: bundle id {app_id}")

        check_keys(
            "Cifra.app",
            app_info,
            {
                "CFBundleExecutable": "Cifra",
                "CFBundlePackageType": "APPL",
                "LSRequiresIPhoneOS": True,
                "MinimumOSVersion": MIN_IOS,
                "CFBundleShortVersionString": app_version,
                "CFBundleVersion": app_build,
            },
        )
        for key in ("UILaunchStoryboardName", "UIApplicationSceneManifest"):
            if key in app_info:
                ok(f"Cifra.app: chiave di lancio {key} presente")
                break
        else:
            fail("Cifra.app: manca UILaunchStoryboardName o UIApplicationSceneManifest")
        platforms = app_info.get("CFBundleSupportedPlatforms") or []
        if "iPhoneOS" in platforms:
            ok("Cifra.app: CFBundleSupportedPlatforms iPhoneOS")
        else:
            fail(f"Cifra.app: CFBundleSupportedPlatforms {platforms}")
        families = app_info.get("UIDeviceFamily") or []
        if families and all(int(family) in (1, 2) for family in families):
            ok(f"Cifra.app: UIDeviceFamily {families}")
        else:
            fail(f"Cifra.app: UIDeviceFamily {families}")
        check_icons(zip_file, app, app_info)

        app_blob = read(zip_file, f"{app}/Cifra", "Cifra.app")
        check_executable("Cifra", app_blob or b"", app_min) if app_blob else None

        nested = sorted(
            {
                name.rsplit("/Info.plist", 1)[0]
                for name in names
                if name.startswith(f"{app}/")
                and name.endswith("/Info.plist")
                and name.rsplit("/Info.plist", 1)[0]
                .rsplit("/", 1)[-1]
                .endswith(BUNDLE_SUFFIXES)
            }
        )
        if not nested:
            fail("la IPA non contiene bundle annidati (manca il widget?)")
        app_slice = macho(app_blob or b"")["slices"]
        app_slice = app_slice[0] if app_slice and "error" not in app_slice[0] else None
        check_load_paths("Cifra", app_slice, name_set, app)

        for bundle in nested:
            label = label_of(bundle)
            info = plistlib.loads(read(zip_file, f"{bundle}/Info.plist", label) or b"")
            if label.endswith((".appex", ".xpc")):
                check_keys(
                    label,
                    info,
                    {
                        "CFBundleIdentifier": None,
                        "CFBundleVersion": app_build,
                        "CFBundleShortVersionString": app_version,
                        "MinimumOSVersion": app_min,
                        "UIDeviceFamily": None,
                    },
                )
                bundle_id = str(info.get("CFBundleIdentifier", ""))
                if not bundle_id.startswith(app_id + "."):
                    fail(f"{label}: bundle id `{bundle_id}` non e' figlio di `{app_id}`")
                else:
                    ok(f"{label}: bundle id coerente ({bundle_id})")
                platforms = info.get("CFBundleSupportedPlatforms") or []
                if "iPhoneOS" in platforms:
                    ok(f"{label}: CFBundleSupportedPlatforms iPhoneOS")
                else:
                    fail(f"{label}: CFBundleSupportedPlatforms {platforms}")
            executable = str(info.get("CFBundleExecutable", ""))
            if not executable:
                fail(f"{label}: CFBundleExecutable assente")
                continue
            blob = read(zip_file, f"{bundle}/{executable}", label)
            if blob is None:
                continue
            slice_info = check_executable(label, blob, app_min)
            check_load_paths(label, slice_info, name_set, app)
            if label.endswith(".appex"):
                extension_point = (info.get("NSExtension") or {}).get(
                    "NSExtensionPointIdentifier"
                )
                if extension_point != "com.apple.widgetkit-extension":
                    fail(f"{label}: NSExtensionPointIdentifier `{extension_point}`")
                else:
                    ok(f"{label}: NSExtension WidgetKit dichiarato")

        check_frameworks(zip_file, app, names)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ipa", type=Path, help="IPA da controllare")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path("."),
        help="cartella dell'app mobile (default: cartella corrente)",
    )
    parser.add_argument(
        "--bundle-id",
        default=None,
        help="bundle id atteso dell'app (es. it.cifra.mobile)",
    )
    args = parser.parse_args()

    if args.ipa is None:
        scan_sources(args.root.resolve())
        scan_plists(args.root.resolve())
    else:
        scan_payload(args.ipa.resolve(), args.bundle_id)

    print()
    if errors:
        for error in errors:
            print(f"ERRORE: {error}")
        print(f"{len(errors)} problemi: la IPA non e' garantita per un iPhone reale.")
        return 1
    print(f"{len(checks)} controlli superati.")
    return 0


if __name__ == "__main__":
    sys.exit(main())

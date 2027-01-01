"""Checks that the desktop shell's Tauri configuration stays as locked down as it is.

Run by .github/workflows/security.yml, and locally with
`python .github/scripts/check_tauri_config.py`. For each of the two desktop
programs, the application (crates/af-desktop) and Assurance Forge Connect
(crates/af-connect-app, #1621), it reads tauri.conf.json and every file
under capabilities, and fails, naming each problem, when:

- the Content Security Policy is missing, allows eval or a remote source,
  allows any source the shell does not use today (each directive's sources
  are listed below, so a new one is a deliberate change made here), or
  leaves out `object-src 'none'`, `base-uri 'none'`, `form-action 'none'` or
  `frame-ancestors 'none'`, which the web build has too (ASVS V3.4.3, V3.4.6,
  SD15);
- a release build could open the devtools: a crate of the workspace turns on
  Tauri's `devtools` feature, for a dependency or in a feature of its own, the
  release profile has debug assertions, or a window asks for devtools (ASVS
  V13.4.2, SD15);
- a capability reaches another window or a remote URL, or grants a
  permission beyond `core:default`;
- the page is given the global Tauri object, the asset protocol, or a
  window that loads a remote URL;
- the built interface is anything but ui/dist (Connect's: ui/dist-connect),
  or the development URL anything but the local development server;
- the application claims files other than its own, by extension (`.sacm`
  alone) or by type (a MIME type or a macOS type of its own alone): `.xmi`
  and `.xml` are other tools' files too (UML models and the rest). Connect
  claims none;
- another Tauri configuration (a platform's, JSON5 or TOML) or a capability
  in a form this check does not read is there, since Tauri would merge or
  load it unchecked;
- the packages' configuration (crates/af-desktop/packaging/packages.conf.json,
  merged over tauri.conf.json by `pnpm --dir ui package`, #793) sets
  anything but `bundle`, so a package cannot loosen what is checked above,
  or claims files the application does not, or turns on an updater;
- a Linux package's MIME types (a file it installs under share/mime) or
  its desktop entry's template claim a type or an extension the
  application does not (Connect, any at all), alias another type or make it a kind of anything
  but XML, or claim files by their content; or the package installs a
  desktop entry of its own beside the bundler's, or a file that sets
  default applications (mimeapps.list and the like) anywhere (#793). A
  folder installed whole is checked file by file, at each file's installed
  path, and both configurations are checked, as the packages' is merged
  over tauri.conf.json's.

Its tests: `python -m unittest discover -s .github/scripts`.

See docs/security/owasp.md (ASVS V3, V13 and V15).
"""

from __future__ import annotations

import json
import posixpath
import re
import sys
import tomllib
import xml.etree.ElementTree as ElementTree
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DESKTOP = ROOT / "crates" / "af-desktop"
CONNECT = ROOT / "crates" / "af-connect-app"

# Each directive the CSP has, with every source it may name. A fetch
# directive not listed falls back to default-src, which is 'self' alone;
# base-uri, form-action and frame-ancestors do not fall back.
CSP = {
    "default-src": {"'self'"},
    # Element styles set by React and DATUM; no script runs from them.
    "style-src": {"'self'", "'unsafe-inline'"},
    "img-src": {"'self'", "data:"},
    "font-src": {"'self'", "data:"},
    # Tauri's IPC: the ipc: scheme, and its fallback on Windows.
    "connect-src": {"'self'", "ipc:", "http://ipc.localhost"},
    # No plugin content, and no <base> to move where relative URLs lead
    # (ASVS V3.4.3).
    "object-src": {"'none'"},
    "base-uri": {"'none'"},
    # The page's forms are read by its script and sent nowhere, and nothing
    # frames it (ASVS V3.4.6).
    "form-action": {"'none'"},
    "frame-ancestors": {"'none'"},
}

# Directives the CSP must have, each with exactly its sources above.
REQUIRED = {name: CSP[name] for name in ("object-src", "base-uri", "form-action", "frame-ancestors")}

# Sources that are never allowed, in any directive.
FORBIDDEN = {
    "*",
    "'unsafe-eval'",
    "'wasm-unsafe-eval'",
    "'unsafe-hashes'",
    "http:",
    "https:",
    "ws:",
    "wss:",
    "blob:",
    "filesystem:",
}

PERMISSIONS = {"core:default"}
WINDOWS = {"main"}
DEV_URL = "http://localhost:5183"
FRONTEND_DIST = "../../ui/dist"
# Each program's folder, with the built page it embeds and its development server.
PROGRAMS = {
    DESKTOP: (FRONTEND_DIST, DEV_URL),
    CONNECT: ("../../ui/dist-connect", "http://localhost:5184"),
}
CONFIG = "tauri.conf.json"
# Merged over CONFIG when the packages are made (#793, DI11): the bundler's
# settings alone.
PACKAGES = Path("packaging") / "packages.conf.json"
PACKAGES_KEYS = {"$schema", "bundle"}
# The files the application is associated with (ARCHITECTURE.md, NC6): by
# extension, by MIME type (Linux) and by macOS type. Its type may conform to
# XML (`exportedType.conformsTo`): that claims no other file.
ASSOCIATED = {"sacm"}
ASSOCIATED_MIME = {"application/vnd.assurance-forge.sacm+xml"}
ASSOCIATED_TYPES = {"com.assuranceforge.sacm"}


def table(value: object) -> dict:
    """A JSON object, or an empty one for a value that is missing or null."""
    return value if isinstance(value, dict) else {}


def parse_csp(csp: str) -> dict[str, list[str]]:
    directives: dict[str, list[str]] = {}
    for part in csp.split(";"):
        words = part.split()
        if not words:
            continue
        name = words[0].lower()
        if name in directives:
            raise ValueError(f"the CSP names {name} twice")
        directives[name] = words[1:]
    return directives


def check_csp(csp: object, problems: list[str]) -> None:
    if not isinstance(csp, str) or not csp.strip():
        problems.append("app.security.csp must be a policy string; without one the page has no CSP")
        return
    try:
        directives = parse_csp(csp)
    except ValueError as error:
        problems.append(str(error))
        return
    if directives.get("default-src") != ["'self'"]:
        problems.append("the CSP's default-src must be 'self' alone")
    for name, sources in REQUIRED.items():
        if name not in directives or set(directives[name]) != sources:
            problems.append(f"the CSP's {name} must be {' '.join(sorted(sources))} alone")
    for name, sources in directives.items():
        if name not in CSP:
            problems.append(f"the CSP's {name} is not one the shell uses; add it to this check if it is meant")
        for source in sources:
            if source.lower() in FORBIDDEN or "*" in source:
                problems.append(f"the CSP's {name} allows {source}, which is never allowed")
            elif source not in CSP.get(name, set()):
                problems.append(f"the CSP's {name} allows {source}, which the shell does not use today")


def check_config(config: dict, problems: list[str], program: Path = DESKTOP) -> None:
    frontend_dist, own_dev_url = PROGRAMS[program]
    app = table(config.get("app"))
    security = table(app.get("security"))
    check_csp(security.get("csp"), problems)
    if security.get("dangerousDisableAssetCspModification"):
        problems.append("app.security.dangerousDisableAssetCspModification must stay off: Tauri adds the hashes and nonces")
    if security.get("devCsp") is not None:
        problems.append(
            "app.security.devCsp must not be set: the policy checked here is the one a release build "
            "(custom-protocol) enforces, and is checked there; a debug build loads the development server "
            "with no CSP at all (#1167)"
        )
    if table(security.get("assetProtocol")).get("enable"):
        problems.append("app.security.assetProtocol must stay off: the page reaches no file but through the core")
    if security.get("capabilities"):
        problems.append("capabilities must be files under the program's capabilities folder, not inline in app.security")
    if app.get("withGlobalTauri"):
        problems.append("app.withGlobalTauri must stay off: it hands window.__TAURI__ to any script in the page")
    windows = [table(window) for window in app.get("windows") or []]
    for window in windows:
        url = window.get("url")
        if url is not None and (not isinstance(url, str) or ":" in url or url.startswith("//")):
            problems.append(f"window {window.get('label')} loads {url}; a window loads only the application's own page")
        if window.get("devtools"):
            problems.append(f"window {window.get('label')} turns devtools on; they are for a debug build, which has them without it")
        if window.get("create", True) is not False:
            problems.append(
                f"window {window.get('label')} is made by Tauri from the configuration; set create to false: "
                "the shell makes it with the guard that keeps its webview on the application's own page (#1081)"
            )
    labels = {window.get("label", "main") for window in windows}
    if labels - WINDOWS:
        problems.append(f"windows {sorted(map(str, labels - WINDOWS))} are not the main window: give each its capability first")
    build = table(config.get("build"))
    if build.get("frontendDist") != frontend_dist:
        problems.append(f"build.frontendDist is {build.get('frontendDist')}; a release loads the built interface, {frontend_dist}, and nothing remote")
    dev_url = build.get("devUrl")
    if dev_url is not None and dev_url != own_dev_url:
        problems.append(f"build.devUrl is {dev_url}; it must be the local development server, {own_dev_url}")
    check_associations(table(config.get("bundle")), problems, program)
    if table(config.get("bundle")).get("createUpdaterArtifacts"):
        problems.append("bundle.createUpdaterArtifacts makes updater artifacts; the application has no updater")
    # The packages' configuration is merged over this one: what this sets for
    # Linux is in the packages too unless they set it again.
    check_linux(CONFIG, table(config.get("bundle")), program, problems, claims=program == DESKTOP)
    if config.get("plugins"):
        problems.append("plugins has configuration; a plugin's scope is a capability's to give, checked here first")


def check_cargo(where: str, manifest: dict, problems: list[str]) -> None:
    """No build of the shell turns on Tauri's `devtools` feature: a debug
    build has devtools without it, and a release build only with it, or with
    debug assertions, which would also let a release build without
    `custom-protocol` through (crates/af-desktop/src/main.rs)."""
    workspace = table(manifest.get("workspace"))
    for held in (manifest, workspace, *(table(target) for target in table(manifest.get("target")).values())):
        for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
            for name, dependency in table(held.get(kind)).items():
                if "devtools" in (table(dependency).get("features") or []):
                    problems.append(f"{where} turns on the devtools feature of {name}; a release build has no devtools")
    for name, enabled in table(manifest.get("features")).items():
        for feature in enabled:
            if feature.rpartition("/")[2] == "devtools":
                problems.append(f"{where}'s feature {name} turns on {feature}; a release build has no devtools")
    release = table(table(manifest.get("profile")).get("release"))
    for profile in (release, *(table(each) for each in table(release.get("package")).values())):
        if profile.get("debug-assertions"):
            problems.append(f"{where} turns debug assertions on in the release profile; Tauri's devtools come with them")


def check_packages(packages: dict, problems: list[str], program: Path = DESKTOP) -> None:
    """The packages' configuration sets the bundler alone."""
    where = PACKAGES.as_posix()
    for key in sorted(set(packages) - PACKAGES_KEYS):
        problems.append(f"{where} sets {key}; it may set the bundler alone, and {CONFIG} the rest")
    bundle = table(packages.get("bundle"))
    check_associations(bundle, problems, program)
    if bundle.get("createUpdaterArtifacts"):
        problems.append(f"{where} makes updater artifacts; the application has no updater")
    check_linux(where, bundle, program, problems, claims=program == DESKTOP)


# Files that set which application opens a type, wherever they lie: a
# package must not choose for the user (mimeapps.list and its
# desktop-specific forms, the older defaults.list, GIO's cache).
DEFAULTS_FILES = re.compile(r"(.*-)?mimeapps\.list|defaults\.list|mimeinfo\.cache", re.IGNORECASE)


def installed_files(destination: str, source: Path) -> list[tuple[str, Path]]:
    """Each file a `files` entry installs, at the path the system reads it
    from: a folder is installed whole, each file at the destination joined
    with its path in the folder."""

    def absolute(path: str) -> str:
        # `./usr//share/mime` and `//usr/share/mime` are `/usr/share/mime`
        # (normpath keeps a leading `//`, which POSIX leaves to the system).
        return "/" + posixpath.normpath("/" + path.replace("\\", "/")).lstrip("/")

    root = absolute(destination)
    if not source.is_dir():
        return [(root, source)]
    return [
        (absolute(f"{root}/{path.relative_to(source).as_posix()}"), path)
        for path in sorted(source.rglob("*"))
        if path.is_file()
    ]


def check_linux(where: str, bundle: dict, base: Path, problems: list[str], claims: bool = True) -> None:
    """A Linux package's own files and desktop entry claim the application's
    type alone, and choose no default application (#793). `base` is the
    folder the bundler reads the sources from. A program that opens no file,
    Connect, installs no type at all: `claims` is false."""
    linux = table(bundle.get("linux"))
    for format_name in ("deb", "rpm", "appimage"):
        settings = table(linux.get(format_name))
        for destination, source in table(settings.get("files")).items():
            for installed, path in installed_files(str(destination), base / str(source)):
                named = f"{where} ({format_name}: {installed})"
                name = posixpath.basename(installed)
                if DEFAULTS_FILES.fullmatch(name):
                    problems.append(f"{named} sets default applications; the user and the system choose them, never a package")
                elif "/share/mime/" in installed + "/" and not claims:
                    problems.append(f"{named} defines a type; only the application opens any")
                elif "/share/mime/" in installed + "/":
                    check_mime_package(named, path, problems)
                elif "/share/applications/" in installed or name.endswith(".desktop"):
                    problems.append(f"{named} installs a desktop entry of its own; the bundler's, from desktopTemplate, is the one that names the types")
        template = settings.get("desktopTemplate")
        if template is not None:
            check_desktop_template(f"{where} ({format_name}: {template})", base / str(template), problems)


MIME_NS = "{http://www.freedesktop.org/standards/shared-mime-info}"


def check_mime_package(where: str, path: Path, problems: list[str]) -> None:
    """A shared-mime-info file a package installs defines the application's own type alone, by its extension alone."""
    try:
        root = ElementTree.parse(path).getroot()
    except (OSError, ElementTree.ParseError) as error:
        problems.append(f"{where}: {error}")
        return
    types = root.findall(f"{MIME_NS}mime-type")
    if not types or len(types) != len(list(root)):
        problems.append(f"{where} must hold mime-type elements alone, at least one")
    for mime_type in types:
        name = mime_type.get("type", "")
        # An alias makes another type ours; a parent other than XML claims more than a case is.
        for alias in mime_type.iter(f"{MIME_NS}alias"):
            problems.append(f"{where} makes {alias.get('type')} an alias of {name}; the application claims {sorted(ASSOCIATED_MIME)} alone")
        for parent in mime_type.iter(f"{MIME_NS}sub-class-of"):
            if parent.get("type") != "application/xml":
                problems.append(f"{where} makes {name} a kind of {parent.get('type')}; a case's file is XML")
        if name.lower() not in ASSOCIATED_MIME:
            problems.append(f"{where} defines the MIME type {name}; the application claims {sorted(ASSOCIATED_MIME)} alone")
        for glob in mime_type.iter(f"{MIME_NS}glob"):
            pattern = glob.get("pattern", "")
            if pattern.lower() not in {f"*.{extension}" for extension in ASSOCIATED}:
                problems.append(f"{where} claims files named {pattern}; the application claims {sorted(ASSOCIATED)} alone")
        for element in mime_type.iter():
            if element.tag in (f"{MIME_NS}magic", f"{MIME_NS}root-XML", f"{MIME_NS}treemagic"):
                problems.append(f"{where} claims files by their content ({element.tag[len(MIME_NS):]}); the application claims its extension alone")


def check_desktop_template(where: str, path: Path, problems: list[str]) -> None:
    """A desktop entry's MIME types are the bundler's, from the file associations checked above."""
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as error:
        problems.append(f"{where}: {error}")
        return
    for line in lines:
        if re.search(r"MimeType\s*=", line) and not re.fullmatch(r"MimeType=\{\{mime_type\}\};?", line.strip()):
            problems.append(f"{where} writes its own MimeType ({line.strip()}); it takes {{{{mime_type}}}}, the file associations', alone")


def names(value: object) -> list[str]:
    """A string or a list of them, as a list; anything else as itself, in one."""
    if isinstance(value, str):
        return [value]
    if isinstance(value, list):
        return [str(each) for each in value]
    return [str(value)]


def check_associations(bundle: dict, problems: list[str], program: Path) -> None:
    """The application claims its own files alone; Connect, which opens none, claims none."""
    associations = bundle.get("fileAssociations") or []
    if associations and program != DESKTOP:
        problems.append("bundle.fileAssociations claims files; only the application opens any")
    for association in associations:
        check_association(table(association), problems)


def check_association(association: dict, problems: list[str]) -> None:
    """One file association claims the application's own files alone."""
    where = "bundle.fileAssociations"
    extensions = association.get("ext")
    if not extensions:
        problems.append(f"{where} has an association with no extension")
    for extension in names(extensions or []):
        named = extension.lower().lstrip(".")
        if named not in ASSOCIATED:
            problems.append(f"{where} claims .{named}; the application claims {sorted(ASSOCIATED)} alone")
    for key in ("mimeType", "mime-type"):
        mime = association.get(key)
        if mime is not None and str(mime).lower() not in ASSOCIATED_MIME:
            problems.append(f"{where} claims the MIME type {mime}; the application claims {sorted(ASSOCIATED_MIME)} alone")
    for key in ("contentTypes", "content-types"):
        for content_type in names(association.get(key) or []):
            if content_type not in ASSOCIATED_TYPES:
                problems.append(f"{where} claims the type {content_type}; the application claims {sorted(ASSOCIATED_TYPES)} alone")
    exported = association.get("exportedType")
    if exported is not None and table(exported).get("identifier") not in ASSOCIATED_TYPES:
        problems.append(f"{where} exports the type {table(exported).get('identifier')}; the application's own is {sorted(ASSOCIATED_TYPES)}")


def capabilities_in(path: Path, problems: list[str]) -> list[dict]:
    """The capabilities a file holds: one, a list, or a list under "capabilities"."""
    held = json.loads(path.read_text(encoding="utf-8"))
    if isinstance(held, dict) and "capabilities" in held:
        held = held["capabilities"]
    if isinstance(held, dict):
        return [held]
    if isinstance(held, list) and all(isinstance(each, dict) for each in held):
        return held
    problems.append(f"{path.name} is not a capability or a list of them")
    return []


def check_capability(path: Path, capability: dict, problems: list[str]) -> None:
    name = f"{path.relative_to(ROOT).as_posix()} ({capability.get('identifier')})"
    if "remote" in capability:
        problems.append(f"{name} grants remote URLs; no remote page may call the shell's commands")
    windows = set(map(str, capability.get("windows") or []))
    if not windows or windows - WINDOWS or any("*" in w for w in windows):
        problems.append(f"{name} must name the main window alone, not {sorted(windows)}")
    if capability.get("webviews"):
        problems.append(f"{name} names webviews; only the main window's page is granted anything")
    for permission in capability.get("permissions") or []:
        identifier = permission if isinstance(permission, str) else table(permission).get("identifier")
        if identifier not in PERMISSIONS:
            problems.append(f"{name} grants {identifier}; the shell uses {sorted(PERMISSIONS)} alone")
        if not isinstance(permission, str) and (table(permission).get("allow") or table(permission).get("deny")):
            problems.append(f"{name} gives {identifier} a scope")


def check_program(program: Path, problems: list[str]) -> int:
    """One program's configuration; how many capabilities it holds."""
    # Tauri merges a platform's configuration over this one, and reads
    # JSON5 and TOML too: only the one file checked here may exist.
    for path in sorted(program.iterdir()):
        lowered = path.name.lower()
        if path.is_file() and lowered != CONFIG and (lowered.startswith("tauri.") or lowered == "tauri.toml"):
            problems.append(f"{path.name}: Tauri would read it beside {CONFIG}, unchecked; put the setting in {CONFIG}")
    config = json.loads((program / CONFIG).read_text(encoding="utf-8"))
    check_config(table(config), problems, program)
    packages_path = program / PACKAGES
    if packages_path.is_file():
        check_packages(table(json.loads(packages_path.read_text(encoding="utf-8"))), problems, program)
    else:
        problems.append(f"{PACKAGES.as_posix()} is missing: the packages are made from it")
    # Tauri loads every file under capabilities/, in any folder, as JSON,
    # JSON5 or TOML: each must be JSON, read here.
    files = sorted(path for path in (program / "capabilities").rglob("*") if path.is_file())
    capabilities = 0
    for path in files:
        if path.suffix != ".json":
            problems.append(f"{path.relative_to(ROOT).as_posix()}: a capability must be JSON, which this check reads")
            continue
        for capability in capabilities_in(path, problems):
            capabilities += 1
            check_capability(path, capability, problems)
    if capabilities == 0:
        problems.append(f"{program.relative_to(ROOT).as_posix()}/capabilities holds no capability")
    return capabilities


def main() -> int:
    problems: list[str] = []
    # Cargo joins the features every crate of the workspace asks for, and
    # reads the profiles from its root.
    for path in (ROOT / "Cargo.toml", *sorted(DESKTOP.parent.glob("*/Cargo.toml"))):
        check_cargo(path.relative_to(ROOT).as_posix(), tomllib.loads(path.read_text(encoding="utf-8")), problems)
    capabilities = 0
    for program in PROGRAMS:
        # A problem says whose it is.
        own: list[str] = []
        capabilities += check_program(program, own)
        problems.extend(f"{program.name}: {problem}" for problem in own)
    for problem in problems:
        print(f"::error title=Tauri configuration::{problem}")
    if problems:
        print(f"{len(problems)} problem(s) in the Tauri configuration")
        return 1
    print(f"Tauri configuration: each program's CSP, and {capabilities} capability(ies), as locked down as expected")
    return 0


if __name__ == "__main__":
    sys.exit(main())

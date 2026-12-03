"""Checks that the desktop shell's Tauri configuration stays as locked down as it is.

Run by .github/workflows/security.yml, and locally with
`python .github/scripts/check_tauri_config.py`. It reads
crates/af-desktop/tauri.conf.json and crates/af-desktop/capabilities/*.json
and fails, naming each problem, when:

- the Content Security Policy is missing, allows eval or a remote source, or
  allows any source the shell does not use today (each directive's sources
  are listed below, so a new one is a deliberate change made here);
- a capability reaches another window or a remote URL, or grants a
  permission beyond `core:default`;
- the page is given the global Tauri object, the asset protocol, or a
  window that loads a remote URL;
- the development URL is anything but the local development server.

See docs/security/owasp.md (ASVS V3, V13 and V15).
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DESKTOP = ROOT / "crates" / "af-desktop"

# Each directive the CSP has, with every source it may name. A directive not
# listed falls back to default-src, which is 'self' alone.
CSP = {
    "default-src": {"'self'"},
    # Element styles set by React and DATUM; no script runs from them.
    "style-src": {"'self'", "'unsafe-inline'"},
    "img-src": {"'self'", "data:"},
    "font-src": {"'self'", "data:"},
    # Tauri's IPC: the ipc: scheme, and its fallback on Windows.
    "connect-src": {"'self'", "ipc:", "http://ipc.localhost"},
}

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
    for name, sources in directives.items():
        if name not in CSP:
            problems.append(f"the CSP's {name} is not one the shell uses; add it to this check if it is meant")
        for source in sources:
            if source.lower() in FORBIDDEN or "*" in source:
                problems.append(f"the CSP's {name} allows {source}, which is never allowed")
            elif source not in CSP.get(name, set()):
                problems.append(f"the CSP's {name} allows {source}, which the shell does not use today")


def check_config(config: dict, problems: list[str]) -> None:
    app = config.get("app", {})
    security = app.get("security", {})
    check_csp(security.get("csp"), problems)
    if security.get("dangerousDisableAssetCspModification"):
        problems.append("app.security.dangerousDisableAssetCspModification must stay off: Tauri adds the hashes and nonces")
    if security.get("devCsp") is not None:
        problems.append("app.security.devCsp must not be set: the development build keeps the same policy")
    if security.get("assetProtocol", {}).get("enable"):
        problems.append("app.security.assetProtocol must stay off: the page reaches no file but through the core")
    if security.get("capabilities"):
        problems.append("capabilities must be files under crates/af-desktop/capabilities, not inline in app.security")
    if app.get("withGlobalTauri"):
        problems.append("app.withGlobalTauri must stay off: it hands window.__TAURI__ to any script in the page")
    for window in app.get("windows", []):
        url = window.get("url")
        if url is not None and (":" in url or url.startswith("//")):
            problems.append(f"window {window.get('label')} loads {url}; a window loads only the application's own page")
    labels = {window.get("label", "main") for window in app.get("windows", [])}
    if labels - WINDOWS:
        problems.append(f"windows {sorted(labels - WINDOWS)} are not the main window: give each its capability first")
    dev_url = config.get("build", {}).get("devUrl")
    if dev_url is not None and dev_url != DEV_URL:
        problems.append(f"build.devUrl is {dev_url}; it must be the local development server, {DEV_URL}")
    if config.get("plugins"):
        problems.append("plugins has configuration; a plugin's scope is a capability's to give, checked here first")


def check_capability(path: Path, capability: dict, problems: list[str]) -> None:
    name = path.name
    if "remote" in capability:
        problems.append(f"{name} grants remote URLs; no remote page may call the shell's commands")
    windows = set(capability.get("windows", []))
    if not windows or windows - WINDOWS or any("*" in w for w in windows):
        problems.append(f"{name} must name the main window alone, not {sorted(windows)}")
    if capability.get("webviews"):
        problems.append(f"{name} names webviews; only the main window's page is granted anything")
    for permission in capability.get("permissions", []):
        identifier = permission if isinstance(permission, str) else permission.get("identifier")
        if identifier not in PERMISSIONS:
            problems.append(f"{name} grants {identifier}; the shell uses {sorted(PERMISSIONS)} alone")
        if not isinstance(permission, str) and (permission.get("allow") or permission.get("deny")):
            problems.append(f"{name} gives {identifier} a scope")


def main() -> int:
    problems: list[str] = []
    config = json.loads((DESKTOP / "tauri.conf.json").read_text(encoding="utf-8"))
    check_config(config, problems)
    capabilities = sorted((DESKTOP / "capabilities").glob("*.json"))
    if not capabilities:
        problems.append("crates/af-desktop/capabilities holds no capability")
    for path in capabilities:
        check_capability(path, json.loads(path.read_text(encoding="utf-8")), problems)
    for problem in problems:
        print(f"::error title=Tauri configuration::{problem}")
    if problems:
        print(f"{len(problems)} problem(s) in the Tauri configuration")
        return 1
    print(f"Tauri configuration: CSP and {len(capabilities)} capability file(s) as locked down as expected")
    return 0


if __name__ == "__main__":
    sys.exit(main())

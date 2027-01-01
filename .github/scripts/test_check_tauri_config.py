"""The rules of check_tauri_config.py fire: the Linux package rules (#793),
the Content Security Policy's required directives (ASVS V3.4.3 and V3.4.6,
#920, #1180), devtools off in a release build (ASVS V13.4.2, #1180) and the
capabilities the page is given (ASVS V13.2.2, SD15).

    python -m unittest discover -s .github/scripts

Each Linux test hands the checker a Linux bundle that claims more than the
application's own `.sacm` files, in a scratch folder, and expects it
refused. Each CSP test hands it a policy without one of the directives at
`'none'`, or with it loosened, and expects it refused; each devtools test a
manifest or a window that turns them on; each capability test one that grants
the page more than `core:default` in the main window. The repository's own
configuration is expected to pass them all.
"""

from __future__ import annotations

import json
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import check_tauri_config as gate  # noqa: E402

MIME = "application/vnd.assurance-forge.sacm+xml"


def mime_file(inner: str, glob: str = "*.sacm") -> str:
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">\n'
        f'  <mime-type type="{MIME}">\n'
        '    <sub-class-of type="application/xml"/>\n'
        f'    <glob pattern="{glob}"/>\n'
        f"    {inner}\n"
        "  </mime-type>\n"
        "</mime-info>\n"
    )


GOOD_TEMPLATE = "[Desktop Entry]\nExec={{exec}} %f\nMimeType={{mime_type}};\n"


class LinuxPackages(unittest.TestCase):
    def setUp(self) -> None:
        self.scratch = tempfile.TemporaryDirectory()
        self.base = Path(self.scratch.name)

    def tearDown(self) -> None:
        self.scratch.cleanup()

    def write(self, relative: str, text: str) -> str:
        path = self.base / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return relative

    def problems(self, deb: dict) -> list[str]:
        problems: list[str] = []
        gate.check_linux("test", {"linux": {"deb": deb}}, self.base, problems)
        return problems

    def refused(self, deb: dict, words: str) -> None:
        problems = self.problems(deb)
        self.assertTrue(any(words in problem for problem in problems), f"not refused ({words}): {problems}")

    def test_a_good_mime_file_and_template_pass(self) -> None:
        deb = {
            "files": {"/usr/share/mime/packages/af.xml": self.write("af.xml", mime_file(""))},
            "desktopTemplate": self.write("af.desktop", GOOD_TEMPLATE),
        }
        self.assertEqual(self.problems(deb), [])

    def test_an_alias_is_refused(self) -> None:
        source = self.write("af.xml", mime_file('<alias type="application/xml"/>'))
        self.refused({"files": {"/usr/share/mime/packages/af.xml": source}}, "an alias of")

    def test_a_magic_rule_is_refused(self) -> None:
        source = self.write("af.xml", mime_file('<magic><match type="string" value="&lt;?xml" offset="0"/></magic>'))
        self.refused({"files": {"/usr/share/mime/packages/af.xml": source}}, "by their content (magic)")

    def test_another_glob_is_refused(self) -> None:
        source = self.write("af.xml", mime_file("", glob="*.xml"))
        self.refused({"files": {"/usr/share/mime/packages/af.xml": source}}, "claims files named *.xml")

    def test_a_folder_installed_higher_up_is_checked_file_by_file(self) -> None:
        self.write("share/mime/packages/x.xml", mime_file("", glob="*.xml"))
        self.write("share/applications/x.desktop", "[Desktop Entry]\nMimeType=application/xml;\n")
        deb = {"files": {"/usr/share": "share"}}
        self.refused(deb, "(deb: /usr/share/mime/packages/x.xml) claims files named *.xml")
        self.refused(deb, "(deb: /usr/share/applications/x.desktop) installs a desktop entry of its own")

    def test_an_unnormalised_path_is_checked_where_it_lands(self) -> None:
        source = self.write("af.xml", mime_file("", glob="*.xml"))
        self.refused({"files": {"./usr//share/mime/packages/af.xml": source}}, "claims files named *.xml")

    def test_default_applications_are_refused_anywhere(self) -> None:
        for destination in ("/etc/xdg/mimeapps.list", "/usr/share/applications/defaults.list", "/etc/xdg/gnome-mimeapps.list"):
            source = self.write("defaults", "[Default Applications]\napplication/xml=x.desktop\n")
            self.refused({"files": {destination: source}}, "sets default applications")

    def test_a_template_with_its_own_mime_type_is_refused(self) -> None:
        for line in ("MimeType=text/xml;", "{{#if name}}MimeType=text/xml;{{/if}}"):
            template = self.write("af.desktop", f"[Desktop Entry]\n{line}\n")
            self.refused({"desktopTemplate": template}, "writes its own MimeType")

    def test_tauri_conf_json_is_checked_too(self) -> None:
        source = self.write("af.xml", mime_file('<alias type="application/xml"/>'))
        problems: list[str] = []
        gate.check_config({"bundle": {"linux": {"rpm": {"files": {"/usr/share/mime/packages/af.xml": str(self.base / source)}}}}}, problems)
        # check_config reads sources from the desktop crate: the scratch path is
        # absolute, so the join keeps it.
        self.assertTrue(any(gate.CONFIG in p and "an alias of" in p for p in problems), problems)

    def test_a_window_tauri_makes_without_the_guard_is_refused(self) -> None:
        for window in ({"label": "main"}, {"label": "main", "create": True}):
            problems: list[str] = []
            gate.check_config({"build": {"frontendDist": gate.FRONTEND_DIST}, "app": {"windows": [window]}}, problems)
            self.assertTrue(any("set create to false" in p for p in problems), problems)
        problems = []
        gate.check_config({"build": {"frontendDist": gate.FRONTEND_DIST}, "app": {"windows": [{"label": "main", "create": False}]}}, problems)
        self.assertFalse(any("set create to false" in p for p in problems), problems)

    def test_connect_claims_no_file_and_loads_its_own_page(self) -> None:
        problems: list[str] = []
        gate.check_config({"build": {"frontendDist": gate.FRONTEND_DIST}, "bundle": {"fileAssociations": [{"ext": ["sacm"]}]}}, problems, gate.CONNECT)
        self.assertTrue(any("only the application opens any" in p for p in problems), problems)
        self.assertTrue(any("ui/dist-connect" in p for p in problems), problems)

    def test_updater_artifacts_are_refused_in_both_configurations(self) -> None:
        bundle = {"createUpdaterArtifacts": True}
        for check in (gate.check_config, gate.check_packages):
            problems: list[str] = []
            check({"bundle": bundle}, problems)
            self.assertTrue(any("has no updater" in p for p in problems), problems)

    def test_connect_defines_no_type(self) -> None:
        # The application's own type, which the application may define.
        source = self.write("af.xml", mime_file(""))
        bundle = {"linux": {"deb": {"files": {"/usr/share/mime/packages/af.xml": str(self.base / source)}}}}
        for check in (
            lambda problems, program: gate.check_packages({"bundle": bundle}, problems, program),
            lambda problems, program: gate.check_config({"bundle": bundle}, problems, program),
        ):
            for program, refused in ((gate.CONNECT, True), (gate.DESKTOP, False)):
                problems: list[str] = []
                check(problems, program)
                self.assertEqual(any("defines a type" in p for p in problems), refused, problems)

    def test_the_repository_configuration_passes(self) -> None:
        for name in (gate.CONFIG, gate.PACKAGES):
            config = json.loads((gate.DESKTOP / name).read_text(encoding="utf-8"))
            problems: list[str] = []
            gate.check_linux(str(name), gate.table(config.get("bundle")), gate.DESKTOP, problems)
            self.assertEqual(problems, [], name)



class ContentSecurityPolicy(unittest.TestCase):
    """The desktop's CSP holds its four directives at 'none', as the web build's does (ASVS V3.4.3, V3.4.6, SD15)."""

    def problems(self, csp: str) -> list[str]:
        problems: list[str] = []
        gate.check_csp(csp, problems)
        return problems

    def test_the_repository_policy_passes(self) -> None:
        config = json.loads((gate.DESKTOP / gate.CONFIG).read_text(encoding="utf-8"))
        self.assertEqual(self.problems(config["app"]["security"]["csp"]), [])

    def test_a_policy_without_each_directive_at_none_is_refused(self) -> None:
        held = "default-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
        self.assertEqual(self.problems(held), [])
        for name in ("object-src", "base-uri", "form-action", "frame-ancestors"):
            without = "; ".join(part for part in held.split("; ") if not part.startswith(name))
            self.assertTrue(any(name in p for p in self.problems(without)), f"{name} left out: {self.problems(without)}")
            loosened = held.replace(f"{name} 'none'", f"{name} 'self'")
            self.assertTrue(any(name in p for p in self.problems(loosened)), f"{name} 'self': {self.problems(loosened)}")


class Devtools(unittest.TestCase):
    """No release build has devtools: Tauri's feature stays off (ASVS V13.4.2, SD15)."""

    def problems(self, manifest: str) -> list[str]:
        problems: list[str] = []
        gate.check_cargo("Cargo.toml", tomllib.loads(manifest), problems)
        return problems

    def test_the_repository_manifests_pass(self) -> None:
        for path in (gate.ROOT / "Cargo.toml", gate.DESKTOP / "Cargo.toml"):
            self.assertEqual(self.problems(path.read_text(encoding="utf-8")), [], path)

    def test_a_manifest_that_turns_devtools_on_is_refused(self) -> None:
        for manifest in (
            '[dependencies]\ntauri = { version = "2", features = ["devtools"] }',
            '[dependencies.tauri]\nversion = "2"\nfeatures = ["test", "devtools"]',
            '[dev-dependencies]\ntauri = { version = "2", features = ["devtools"] }',
            "[target.'cfg(windows)'.dependencies]\ntauri = { version = \"2\", features = [\"devtools\"] }",
            '[workspace.dependencies]\ntauri = { version = "2", features = ["devtools"] }',
            '[features]\ndebugging = ["tauri/devtools"]',
            '[features]\ndebugging = ["tauri?/devtools"]',
        ):
            self.assertEqual(len(self.problems(manifest)), 1, manifest)

    def test_a_release_profile_with_debug_assertions_is_refused(self) -> None:
        for manifest in (
            "[profile.release]\ndebug-assertions = true",
            "[profile.release.package.tauri]\ndebug-assertions = true",
        ):
            self.assertEqual(len(self.problems(manifest)), 1, manifest)
        self.assertEqual(self.problems("[profile.dev]\ndebug-assertions = true"), [])

    def test_a_window_that_turns_devtools_on_is_refused(self) -> None:
        problems: list[str] = []
        gate.check_config({"app": {"windows": [{"label": "main", "create": False, "devtools": True}]}}, problems)
        self.assertTrue(any("devtools" in p for p in problems), problems)


class Capabilities(unittest.TestCase):
    """The page is given `core:default` in the main window alone, with no remote URL (ASVS V13.2.2, SD15)."""

    HELD = {"identifier": "default", "windows": ["main"], "permissions": ["core:default"]}

    def problems(self, **changed: object) -> list[str]:
        problems: list[str] = []
        path = gate.DESKTOP / "capabilities" / "default.json"
        gate.check_capability(path, {**self.HELD, **changed}, problems)
        return problems

    def refused(self, words: str, **changed: object) -> None:
        problems = self.problems(**changed)
        self.assertEqual(len(problems), 1, f"{changed}: {problems}")
        self.assertIn(words, problems[0])

    def test_the_repository_capabilities_pass(self) -> None:
        self.assertEqual(self.problems(), [])
        for program in gate.PROGRAMS:
            files = sorted((program / "capabilities").rglob("*.json"))
            self.assertTrue(files, program)
            for path in files:
                problems: list[str] = []
                held = gate.capabilities_in(path, problems)
                self.assertTrue(held, path)
                for capability in held:
                    gate.check_capability(path, capability, problems)
                self.assertEqual(problems, [], path)

    def test_a_permission_beyond_core_default_is_refused(self) -> None:
        for permission in ("http:default", "websocket:default", "shell:allow-open", "core:webview:allow-create-webview"):
            self.refused(permission, permissions=["core:default", permission])
            self.refused(permission, permissions=["core:default", {"identifier": permission}])

    def test_a_scope_on_a_permission_is_refused(self) -> None:
        scoped = {"identifier": "core:default", "allow": [{"url": "https://example.com"}]}
        self.refused("a scope", permissions=[scoped])

    def test_a_remote_url_is_refused(self) -> None:
        self.refused("remote", remote={"urls": ["https://example.com"]})

    def test_another_window_or_webview_is_refused(self) -> None:
        for windows in (["main", "other"], ["*"], []):
            self.refused("main window alone", windows=windows)
        self.refused("webviews", webviews=["main"])


if __name__ == "__main__":
    unittest.main()

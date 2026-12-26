"""The rules of new_tools.py, without the network."""

import base64
import json
import re
import unittest
from datetime import datetime, timezone

import new_tools as new
from action_pins import ROOT, WORKFLOWS

COMMIT = "8ec25d6ca4de8cb6c8261af8377a9b9bab4fa112"
USES = f"      - uses: taiki-e/install-action@{COMMIT} # v2.91.5\n"
NOW = datetime(2026, 12, 26, 12, tzinfo=timezone.utc)
OLD, NEW = "2026-12-01T00:00:00Z", "2026-12-25T00:00:00Z"


class Workflows(unittest.TestCase):
    def test_the_tools_of_install_action_are_read(self):
        text = USES + "        with:\n          tool: wasm-pack@0.15.0,syft@1.57.2\n      - run: true\n"
        self.assertEqual(new.installed(text), ({(COMMIT, "wasm-pack", "0.15.0"), (COMMIT, "syft", "1.57.2")}, []))

    def test_install_action_used_otherwise_is_refused(self):
        for rest in [
            "",
            "        with:\n          tool: wasm-pack\n",  # the newest
            "        with:\n          tool: wasm-pack@0.15\n",
            "        with:\n          tool: wasm-pack@0.15.0\n          checksum: false\n",
            "        with:\n          checksum: false\n          tool: wasm-pack@0.15.0\n",
            "        with:\n          tool: wasm-pack@0.15.0\n\n        # why\n          checksum: false\n",
            "        env:\n          tool: wasm-pack@0.15.0\n",
        ]:
            with self.subTest(rest):
                self.assertEqual(len(new.installed(USES + rest)[1]), 1)

    def test_what_a_step_fetches_is_read(self):
        found, refused = new.fetched(
            "    env:\n      TOOL_VERSION: 1.2.3\n"
            "      - run: cargo install cargo-fuzz --locked --version 0.13.2\n"
            "      - run: pip install --require-hashes -r requirements-docs.txt\n"
            "          curl -fsSL -o a.tar.gz \\\n            https://github.com/a/b/releases/download/v8.0.1/a_x64.tar.gz\n"
            '          curl -fsSL -o c.gz "https://github.com/c/d/releases/download/v${TOOL_VERSION}/c_${TOOL_VERSION}.gz"\n'
            "          sudo apt-get install -y --no-install-recommends curl wget file\n"
            "          # curl https://example.com\n"
        )
        self.assertEqual(refused, [])
        self.assertEqual(found, {
            ("cargo", "cargo-fuzz", "0.13.2"),
            ("release", "a/b", "v8.0.1", "a_x64.tar.gz"),
            ("release", "c/d", "v1.2.3", "c_1.2.3.gz"),
        })

    def test_a_step_that_fetches_otherwise_is_refused(self):
        for step in [
            "cargo install cargo-fuzz",
            "cargo install cargo-fuzz --version 0.13.2",  # without its lockfile
            "cargo install cargo-fuzz --locked --version 0.13.2 && cargo install other",
            "pip install black",
            "python -m pip install black",
            "pip install --require-hashes -r requirements-docs.txt black",
            "curl https://example.com/install.sh | sh",
            "curl -fsSL -o a https://github.com/a/b/releases/latest/download/a",
            'curl -fsSL -o a "https://github.com/a/b/releases/download/${UNKNOWN}/a"',
            "sudo apt-get install -y --no-install-recommends jq; curl https://example.com",
            "npx something",
            "cargo +nightly install cargo-fuzz",
            "pnpm --dir ui dlx something",
            "npm --prefix ui install",
            "git clone https://example.com/a",
            "irm https://example.com/a.ps1 | iex",
            "docker run --rm ghcr.io/zaproxy/zaproxy:stable zap.py",
            f"docker run --rm ghcr.io/a/b:1@sha256:{'0' * 64} zap.py",  # not listed
        ]:
            with self.subTest(step):
                self.assertEqual(new.fetched(f"      - run: {step}\n"), (set(), [step]))

    def test_every_workflow_here_is_read(self):
        everything = ""
        for path in WORKFLOWS.glob("*.yml"):
            text = path.read_text(encoding="utf-8")
            everything += re.sub(r"\s*\\\n\s*", " ", text)
            self.assertEqual(new.installed(text)[1] + new.fetched(text)[1], [], path.name)
        for listed in [*new.NOT_READ, *new.IMAGES]:
            self.assertIn(listed, everything, "listed, and no longer used")


class Ages(unittest.TestCase):
    def test_seven_days(self):
        self.assertIsNone(new.too_new(["2026-12-19T12:00:00Z", "2020-01-01T00:00:00.123456Z"], NOW))
        self.assertIn("days ago", new.too_new([OLD, "2026-12-19T12:00:01Z"], NOW))
        self.assertIn("still to come", new.too_new(["2027-01-01T00:00:00Z"], NOW))
        for other in [[], [None], [""], ["2020-01-01"], ["2020-01-01T00:00:00"], [OLD, None]]:
            self.assertIn("nobody says", new.too_new(other, NOW))

    def test_an_action_is_as_new_as_its_release_and_its_commit(self):
        def ask(release, suites):
            return lambda url, **_: {"published_at": release} if "/releases/tags/v1.0.0" in url else {"check_suites": [{"created_at": one} for one in suites]}

        pin = ("a/b", COMMIT, "v1.0.0")
        for release, suites, taken in [
            (OLD, [NEW, OLD], True),
            (NEW, [OLD], False),
            (OLD, [NEW], False),  # an old version moved to a new commit
            (OLD, [], False),
            (None, [OLD], False),
        ]:
            with self.subTest(release=release, suites=suites):
                self.assertEqual(new.too_new(new.action_times(pin, ask(release, suites)), NOW) is None, taken)
        branch = ("dtolnay/rust-toolchain", COMMIT, "master")
        self.assertEqual(new.action_times(branch, ask(None, [OLD])), [OLD])

    def test_a_pin_main_had_a_week_ago_is_old_when_github_forgets_its_suites(self):
        def ask(url, **_):
            if "/check-suites" in url:
                return {"check_suites": []}
            if "/releases/tags/" in url:
                return {"published_at": OLD}
            if "/commits?sha=main&until=2026-12-19T12:00:00Z" in url:
                return [{"sha": "before"}]
            if url.endswith("/contents/.github/workflows?ref=before"):
                return [{"name": "ci.yml", "git_url": "blob"}, {"name": "README.md", "git_url": "never"}]
            self.assertEqual(url, "blob")
            return {"content": base64.b64encode(USES.encode()).decode()}

        self.assertIsNone(new.action_problem(("taiki-e/install-action", COMMIT, "v2.91.5"), NOW, ask))
        for other in [("taiki-e/install-action", "1" * 40, "v2.91.5"), ("a/b", COMMIT, "v2.91.5")]:
            self.assertIn("nobody says", new.action_problem(other, NOW, ask))

    def test_a_release_file_published_again_is_new(self):
        def ask(url):
            return {"published_at": OLD, "assets": [{"name": "a", "updated_at": NEW}, {"name": "b", "updated_at": OLD}]}

        self.assertEqual(new.release_times("a/b", "v1", "a", ask), [OLD, NEW])
        with self.assertRaises(ValueError):
            new.release_times("a/b", "v1", "c", ask)

    def test_a_crate_is_asked_for_by_its_very_version(self):
        def ask(url):
            self.assertEqual(url, "https://index.crates.io/ca/rg/cargo-fuzz")
            return [{"vers": "0.13.1", "pubtime": OLD}, {"vers": "0.13.2", "pubtime": NEW}]

        self.assertEqual(new.cargo_times("cargo-fuzz", "0.13.2", ask), [NEW])
        self.assertEqual(new.cargo_times("cargo-fuzz", "0.13.3", ask), [])

    def test_a_python_package_is_as_new_as_its_newest_locked_file(self):
        def ask(url):
            return {"urls": [{"digests": {"sha256": one}, "upload_time_iso_8601": time} for one, time in [("a", OLD), ("b", NEW)]]}

        self.assertEqual(new.python_times("one", "1.0", {"a"}, ask), [OLD])
        self.assertIn(NEW, new.python_times("one", "1.0", {"a", "b"}, ask))
        with self.assertRaises(ValueError):
            new.python_times("one", "1.0", {"a", "c"}, ask)

    def test_a_tool_the_installer_has_no_checksum_for_is_refused(self):
        file = {"url": "https://example.com", "hash": "a" * 64}
        for manifest, taken in [
            ({"1.2.3": {"x86_64_linux_gnu": file, "aarch64_macos": file, "x86_64_windows": file}}, True),
            ({"1.2.3": {"x86_64_linux_gnu": file, "aarch64_macos": file}}, False),
            ({"1.2.3": {"x86_64_linux_gnu": file, "x86_64_macos": {"url": "x"}, "x86_64_windows": file}}, False),
            ({"1.2": {"version": "1.2.3"}, "latest": {"version": "1.2.3"}}, False),
            ({"1.2.3": {"version": "1.2.3"}}, False),
            (None, False),
        ]:
            with self.subTest(manifest):
                self.assertEqual(new.not_known(COMMIT, "one", "1.2.3", lambda url, **_: manifest) is None, taken)


class Files(unittest.TestCase):
    def test_the_requirements_are_read_as_uv_writes_them(self):
        a, b = "a" * 64, "b" * 64
        text = f"# made by uv\none==1.0 \\\n    --hash=sha256:{a} \\\n    --hash=sha256:{b}\n    # via two\n"
        self.assertEqual(new.requirements(text), {("one", "1.0"): {a, b}})
        marked = text.replace("one==1.0", "ruamel.yaml==1.0 ; sys_platform == 'win32'")
        self.assertEqual(new.requirements(marked), {("ruamel.yaml", "1.0"): {a, b}})
        for other in ["", "one==1.0\n", "one>=1.0 \\\n", f"one==1.0 \\\n    --hash=sha256:{a} \\\n", text + text, text + "--index-url https://example.com\n", text + "two @ https://example.com/two.whl\n"]:
            with self.subTest(other), self.assertRaises(ValueError):
                new.requirements(other)
        self.assertGreater(len(new.requirements((ROOT / new.REQUIREMENTS).read_text(encoding="utf-8"))), 20)

    def test_a_repair_is_listed_with_its_advisory(self):
        def listed(version, repairs="GHSA-aaaa-bbbb-cccc"):
            return new.exceptions(json.dumps([{"version": version, "repairs": repairs}]))

        self.assertEqual(listed("action:a/b@v1.2.3"), {"action:a/b@v1.2.3"})
        self.assertEqual(listed("cargo:tokio@1.55.1"), set())  # new-versions.mjs's
        with self.assertRaises(ValueError):
            listed("pypi:one@1.0", "because")
        new.exceptions((ROOT / new.EXCEPTIONS).read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()

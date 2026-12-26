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
                self.assertEqual(len(new.installed(USES.replace("taiki-e", "Taiki-E") + rest)[1]), 1)

    def test_what_a_step_fetches_is_read(self):
        found, refused = new.fetched(
            "    env:\n      TOOL_VERSION: 1.2.3\n"
            "      - run: cargo install cargo-fuzz --locked --version 0.13.2\n"
            "      - run: pip install --require-hashes -r requirements-docs.txt\n"
            "      - run: |\n          curl -fsSL -o a.tar.gz \\\n            https://github.com/a/b/releases/download/v8.0.1/a_x64.tar.gz\n"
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
            f"docker run --rm scanner:latest {next(iter(new.IMAGES))} report",  # an argument
            "docker container run ubuntu:latest",
            "podman run ubuntu:latest",
            "/usr/bin/curl https://example.com/tool",
            "pip3.12 install black",
            "npm add some-package",
            "pnpm install --no-frozen-lockfile",
            "pnpm install --frozen-lockfile=false",
            "npm.cmd install some-package",
            "cargo.exe install cargo-fuzz",
            "yarn install",
            f'docker run --rm {next(iter(new.IMAGES))} report "$(curl -fsS https://example.com/version)"',
            "invoke-webrequest https://example.com/a.exe -OutFile a.exe",
            "npm install --no-audit --no-fund",  # the website kit's, elsewhere
            'gh release download "$TAG" --pattern "$file" --dir "$RUNNER_TEMP/out"',
        ]:
            with self.subTest(step):
                self.assertEqual(new.fetched(f"      - run: {step}\n"), (set(), [step]))

    def test_a_command_put_together_from_lines_is_refused(self):
        for step in ["      - run: >-\n          cargo\n          install cargo-fuzz\n", "      - run: cargo\n          install cargo-fuzz\n", "        run:\n          cargo install cargo-fuzz\n"]:
            with self.subTest(step):
                self.assertNotEqual(new.fetched(step)[1], [])
        for step in ["      - run: true\n        env:\n          A: b\n", "      - run: true\n      - run: true\n", "        run: true\n\n  next:\n", "      - run: |\n          true\n"]:
            with self.subTest(step):
                self.assertEqual(new.fetched(step)[1], [])

    def test_the_runners_are_those_the_installer_is_checked_for(self):
        texts = "".join(path.read_text(encoding="utf-8") for path in WORKFLOWS.glob("*.y*ml"))
        runners = set(re.findall(r"\b(?:ubuntu|windows|macos)-(?:latest|\d)[\w.-]*", texts))
        self.assertLessEqual(runners, {"ubuntu-latest", "ubuntu-26.04", "windows-latest", "macos-latest"})

    def test_spaces_hide_no_step(self):
        self.assertEqual(new.fetched("      - run: cargo  install   cargo-fuzz\n"), (set(), ["cargo install cargo-fuzz"]))

    def test_a_step_not_read_is_so_in_its_own_workflow_alone(self):
        for line, (workflow, _) in new.NOT_READ.items():
            self.assertEqual(new.fetched(f"          {line}\n", workflow), (set(), []))
            self.assertEqual(new.fetched(f"          {line}\n", "release.yml"), (set(), [line]))

    def test_a_name_with_two_values_or_one_not_plain_is_not_read(self):
        step = 'curl -fsSL -o a "https://github.com/a/b/releases/download/v${TOOL}/a"'
        read = f"env:\n  TOOL: 1.2.3\n      - run: |\n          {step}\n"
        self.assertEqual(new.fetched(read), ({("release", "a/b", "v1.2.3", "a")}, []))
        for other in ['      TOOL: "1.2.4"', "      TOOL: 1.2.4", "          TOOL=1.2.4", '          export TOOL="$(cat v)"', '          echo "TOOL=1.2.4" >> "$GITHUB_ENV"', '      - run: echo "TOOL=1.2.4" >> "$GITHUB_ENV"', "        env: { TOOL: 1.2.4 }", "      TOOL: ${{ matrix.tool }}", '          $env:TOOL = "1.2.4"', '      "TOOL": 1.2.4']:
            with self.subTest(other):
                self.assertEqual(new.fetched(f"{read}{other}\n"), (set(), [step]))

    def test_every_workflow_here_is_read(self):
        texts, tools, steps = {}, set(), set()
        for path in [*WORKFLOWS.glob("*.yml"), *WORKFLOWS.glob("*.yaml")]:
            text = path.read_text(encoding="utf-8")
            texts[path.name] = re.sub(r"\s*\\\n\s*", " ", text)
            found, refused = new.installed(text)
            self.assertEqual(refused, [], path.name)
            tools |= {name for _, name, _ in found}
            found, refused = new.fetched(text, path.name)
            self.assertEqual(refused, [], path.name)
            steps |= {one[:2] for one in found}
        # What is known to be there is found: a check that finds nothing refuses nothing.
        self.assertLessEqual({"wasm-pack", "osv-scanner", "cargo-deny"}, tools)
        self.assertLessEqual({("cargo", "cargo-fuzz"), ("release", "gitleaks/gitleaks")}, steps)
        for line, (workflow, _) in new.NOT_READ.items():
            self.assertIn(line, texts[workflow], "listed, and no longer used")
        for image in new.IMAGES:
            self.assertIn(image, "".join(texts.values()), "listed, and no longer used")


class Ages(unittest.TestCase):
    def test_seven_days(self):
        self.assertIsNone(new.too_new(["2026-12-19T12:00:00Z", "2020-01-01T00:00:00.123456Z"], NOW))
        self.assertIn("days ago", new.too_new([OLD, "2026-12-19T12:00:01Z"], NOW))
        self.assertIn("still to come", new.too_new(["2027-01-01T00:00:00Z"], NOW))
        # Not a second short of it, nor a part of one.
        self.assertIn("days ago", new.too_new(["2026-12-19T12:00:00.900000Z"], NOW))
        for other in [[], [None], [""], ["2020-01-01"], ["2020-01-01T00:00:00"], [OLD, None], [NEW, None]]:
            self.assertIn("nobody says", new.too_new(other, NOW))

    def test_an_exception_answers_only_what_is_known_to_be_new(self):
        self.assertIsInstance(new.too_new([OLD, NEW], NOW), new.Young)
        for other in [[NEW, None], [None, NEW], [NEW, "2027-01-01T00:00:00Z"], ["2027-01-01T00:00:00Z", NEW]]:
            self.assertNotIsInstance(new.too_new(other, NOW), new.Young)

    def test_an_action_is_as_new_as_its_release_and_its_commit(self):
        def ask(release, suites):
            def answer(url, **_):
                if "/releases/tags/v1.0.0" in url:
                    return {"published_at": release}
                if "/check-suites" in url:
                    return {"check_suites": [{"created_at": one} for one in suites]}
                return []  # main had no workflows

            return answer

        pin = ("a/b", COMMIT, "v1.0.0")
        for release, suites, taken in [
            (OLD, [NEW, OLD], True),
            (NEW, [OLD], False),
            (OLD, [NEW], False),  # an old version moved to a new commit
            (OLD, [], False),
            (None, [OLD], False),
        ]:
            with self.subTest(release=release, suites=suites):
                self.assertEqual(new.action_problem(pin, NOW, ask(release, suites)) is None, taken)
        branch = ("dtolnay/rust-toolchain", COMMIT, "master")
        self.assertIsNone(new.action_problem(branch, NOW, ask(None, [OLD])))
        self.assertIn("days ago", new.action_problem(branch, NOW, ask(None, [NEW])))
        self.assertEqual(new.action_label(branch), f"action:dtolnay/rust-toolchain@{COMMIT}")
        self.assertEqual(new.action_label(pin), f"action:a/b@{COMMIT}")
        # A new release does not hide that nobody knows its commit.
        for release, suites, young in [(NEW, [OLD], True), (NEW, [NEW], True), (OLD, [NEW], True), (NEW, [], False), (None, [NEW], False)]:
            self.assertEqual(isinstance(new.action_problem(pin, NOW, ask(release, suites)), new.Young), young)

    def test_an_exception_for_the_installer_is_none_for_its_tools(self):
        installer, tool = f"action:{new.INSTALLER}@{COMMIT}", "tool:wasm-pack@0.15.0"
        said = {(installer, COMMIT): new.Young("new"), (tool, COMMIT): None, ("tool:cargo-fuzz@0.13.2", "cargo-fuzz", "0.13.2"): None}
        self.assertEqual(len(new.judged(said, set())[0]), 1)
        self.assertEqual(new.judged(said, {installer})[1], {installer})
        self.assertIn(tool, new.judged(said, {installer})[0][0])
        self.assertEqual(new.judged(said, {installer, tool}), ([], {installer, tool}))
        self.assertEqual(new.judged({("pypi:a@1", ""): "nobody says"}, {"pypi:a@1"}), (["pypi:a@1: nobody says"], set()))

    def test_a_pin_main_had_a_week_ago_is_old_when_github_forgets_its_suites(self):
        def ask(url, **_):
            if "/check-suites" in url:
                return {"check_suites": []}
            if "/releases/tags/" in url:
                return {"published_at": NEW if url.endswith("/v2.91.6") else OLD}
            if "/activity?ref=refs/heads/main&time_period=week&direction=asc" in url:
                return [{"before": "before", "after": "after"}]
            if url.endswith("/contents/.github/workflows?ref=before"):
                return [{"name": "ci.yml", "git_url": "blob"}, {"name": "README.md", "git_url": "never"}]
            self.assertEqual(url, "blob")
            return {"content": base64.b64encode(USES.encode()).decode()}

        self.assertIsNone(new.action_problem(("taiki-e/install-action", COMMIT, "v2.91.5"), NOW, ask))
        for other in [("taiki-e/install-action", "1" * 40, "v2.91.5"), ("a/b", COMMIT, "v2.91.5")]:
            self.assertIn("nobody says", new.action_problem(other, NOW, ask))
        # A new version of the very commit: its release is new all the same.
        self.assertIn("days ago", new.action_problem(("taiki-e/install-action", COMMIT, "v2.91.6"), NOW, ask))

    def test_main_is_as_it_was_only_when_github_says_so(self):
        def ask(moved):
            return lambda url, **_: moved if "/activity?" in url else [{"name": "ci.yml", "git_url": "blob"}] if url.endswith("ref=main") else {"content": base64.b64encode(USES.encode()).decode()}

        self.assertEqual(new.pinned_before(ask([])), {("taiki-e/install-action", COMMIT)})
        for other in [None, {}]:
            with self.assertRaises(ValueError):
                new.pinned_before(ask(other))

    def test_a_release_file_published_again_is_new(self):
        def ask(url):
            return {"published_at": OLD, "assets": [{"name": "a", "updated_at": NEW}, {"name": "b", "updated_at": OLD}]}

        self.assertEqual(new.release_times("a/b", "v1", "a", ask), [OLD, NEW])
        with self.assertRaises(ValueError):
            new.release_times("a/b", "v1", "c", ask)

    def test_a_crate_is_asked_for_by_its_very_version(self):
        def ask(url):
            self.assertEqual(url, "https://index.crates.io/ca/rg/cargo-fuzz")
            return [{"name": name, "vers": vers, "pubtime": time} for name, vers, time in [("cargo-fuzz", "0.13.1", OLD), ("cargo-fuzz", "0.13.2", NEW), ("other", "0.13.3", OLD), ("cargo-fuzz", "0.13.4", OLD), ("cargo-fuzz", "0.13.4", OLD)]]

        self.assertEqual(new.cargo_times("cargo-fuzz", "0.13.2", ask), [NEW])
        for other in ["0.13.3", "0.13.4", "0.13.5"]:
            self.assertEqual(new.cargo_times("cargo-fuzz", other, ask), [])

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
            ({"1.2.3": {"aarch64_linux_gnu": file, "aarch64_macos": file, "x86_64_windows": file}}, False),
            ({"1.2.3": {"x86_64_linux_gnu": file, "aarch64_macos": file, "x86_64_windows": file, "other": "x"}}, False),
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
        for other in ["", "one==1.0\n", "one>=1.0 \\\n", f"one==1.0 \\\n    --hash=sha256:{a} \\\n", text + text, text + "--index-url https://example.com\n", text + "two @ https://example.com/two.whl\n", marked.replace("'win32'", f"'win32' --hash=sha256:{b}")]:
            with self.subTest(other), self.assertRaises(ValueError):
                new.requirements(other)
        self.assertGreater(len(new.requirements((ROOT / new.REQUIREMENTS).read_text(encoding="utf-8"))), 20)

    def test_a_repair_is_listed_with_its_advisory(self):
        def listed(version, repairs="GHSA-aaaa-bbbb-cccc"):
            return new.exceptions(json.dumps([{"version": version, "repairs": repairs}]))

        self.assertEqual(listed(f"action:a/b@{COMMIT}"), {f"action:a/b@{COMMIT}"})
        self.assertEqual(listed("cargo:tokio@1.55.1"), set())  # new-versions.mjs's
        with self.assertRaises(ValueError):
            listed("pypi:one@1.0", "because")
        new.exceptions((ROOT / new.EXCEPTIONS).read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()

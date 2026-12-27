"""The rules of new_tools.py, without the network."""

import base64
import contextlib
import http.client
import io
import json
import re
import unittest
import urllib.error
from datetime import datetime, timezone
from unittest import mock

import new_tools as new
from action_pins import ROOT, WORKFLOWS

COMMIT = "8ec25d6ca4de8cb6c8261af8377a9b9bab4fa112"
USES = f"      - uses: taiki-e/install-action@{COMMIT} # v2.91.5\n"
NOW = datetime(2026, 12, 26, 12, tzinfo=timezone.utc)
OLD, NEW = "2026-12-01T00:00:00Z", "2026-12-25T00:00:00Z"


class Asking(unittest.TestCase):
    """A server that is away for some seconds is waited for, one that stays away is not let through (#1785)."""

    def asked(self, answers):
        """What `ask` gives when the server answers so, one after the other, the last from then on; and how long it waited."""
        clock, given = [1000.0], []

        def slept(seconds):
            clock[0] += seconds

        def urlopen(request, timeout):
            answer = answers[min(len(given), len(answers) - 1)]
            given.append(answer)
            if isinstance(answer, int):
                raise urllib.error.HTTPError(request.full_url, answer, "", None, None)
            if isinstance(answer, Exception):
                raise answer
            return contextlib.nullcontext(mock.Mock(read=lambda: answer))

        with mock.patch.object(new.time, "sleep", slept), mock.patch.object(new.time, "monotonic", lambda: clock[0]), \
                mock.patch.object(new.urllib.request, "urlopen", urlopen), mock.patch.object(new, "_first_wait", self.first):
            try:
                got = new.ask("https://raw.githubusercontent.com/a/b/c/d.json")
            except RuntimeError as error:
                got = str(error)
        return got, len(given), clock[0] - 1000

    def setUp(self):
        self.first = []

    def test_a_server_away_for_a_minute_is_waited_for(self):
        for away in [503, 500, 502, urllib.error.URLError("reset"), ConnectionResetError(), TimeoutError(), http.client.IncompleteRead(b"")]:
            with self.subTest(away):
                self.first = []
                got, _, waited = self.asked([away, away, away, away, b"[1]"])
                self.assertEqual(got, [1])
                self.assertGreaterEqual(waited, 55)

    def test_a_server_that_stays_away_is_an_error(self):
        for away, says in [(503, "answered 503"), (ConnectionResetError("gone"), "gone")]:
            with self.subTest(away):
                self.first = []
                got, times, waited = self.asked([away])
                self.assertIn(says, got)
                self.assertEqual(times, len(new.WAITS) + 1)
                self.assertTrue(60 <= waited <= 120, waited)

    def test_an_answer_that_will_not_change_is_not_asked_for_again(self):
        for code in (401, 404):
            got, times, waited = self.asked([code, b"[1]"])
            self.assertEqual((got.endswith(f"answered {code}"), times, waited), (True, 1, 0))

    def test_all_together_wait_five_minutes_at_most(self):
        # Many files on a server that stays away: the check fails, and not the job's time limit.
        self.first = [1000.0 - new.PATIENCE]
        got, times, waited = self.asked([503])
        self.assertIn("answered 503", got)
        self.assertEqual((times, waited), (1, 0))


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
            self.assertEqual(new.compilers(text)[1], [], path.name)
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


class Compilers(unittest.TestCase):
    USE = f"      - uses: dtolnay/rust-toolchain@{COMMIT} # master\n"

    STEP = "".join(f"        {line}  # why\n" for line in new.DECLARED_BY)

    def test_the_compilers_of_a_workflow_are_read(self):
        text = self.USE + "        with:\n          toolchain: nightly-2026-11-25\n          targets: x\n"
        self.assertEqual(new.compilers(text), ({"nightly-2026-11-25"}, []))
        text = self.STEP + self.USE + f"        # why\n        with:\n          toolchain: {new.DECLARED}\n"
        self.assertEqual(new.compilers(text), (set(), []))
        self.assertEqual(new.compilers(f"      - uses: Swatinem/rust-cache@{COMMIT} # v2\n"), (set(), []))

    def test_the_declared_version_is_read_from_a_manifest(self):
        step = self.USE + f"        with:\n          toolchain: {new.DECLARED}\n"
        self.assertEqual(new.compilers(self.STEP + step), (set(), []))
        # Another value, another output, another step between, and another job.
        for before in [
            "",
            "          version=stable\n",
            self.STEP.replace(new.DECLARED_BY[3], "version=stable"),
            self.STEP.replace(new.DECLARED_BY[5], 'echo "version=stable" >> "$GITHUB_OUTPUT"'),
            self.STEP + '          echo "version=stable" >> "$GITHUB_OUTPUT"\n',
            self.STEP + "  another:\n    steps:\n",
        ]:
            with self.subTest(before):
                self.assertTrue(new.compilers(before + step)[1])
        self.assertEqual(len(new.compilers('          echo "RUSTUP_TOOLCHAIN=$version" >> "$GITHUB_ENV"\n')[1]), 1)
        self.assertEqual(len(new.compilers(self.STEP + step + '          echo "RUSTUP_TOOLCHAIN=stable" >> "$GITHUB_ENV"\n')[1]), 1)
        self.assertEqual(new.compilers("            manifest: crates/a/Cargo.toml\n" + self.STEP + step)[1], [])
        for other in ["manifest: other.txt", "matrix: {manifest: [other.txt]}", '"manifest": other.txt', "manifest: ${{ inputs.manifest }}"]:
            with self.subTest(other):
                self.assertEqual(len(new.compilers(f"            {other}\n" + self.STEP + step)[1]), 1)

    def test_a_step_that_writes_the_file_rustup_reads_is_refused(self):
        for step in ["echo nightly > rust-toolchain", "cp fuzz/rust-toolchain.toml .", "git diff --exit-code -- a; echo stable > rust-toolchain"]:
            with self.subTest(step):
                self.assertEqual(len(new.compilers(f"      - run: {step}\n")[1]), 1)
        for line in ["      - rust-toolchain.toml\n", "        run: git diff --exit-code -- Cargo.lock rust-toolchain.toml\n", "      - run: cargo test   # by rust-toolchain.toml\n"]:
            with self.subTest(line):
                self.assertEqual(new.compilers(line), (set(), []))

    def test_another_action_that_installs_a_compiler_is_refused(self):
        for text in [
            f"      - uses: actions-rust-lang/setup-rust-toolchain@{COMMIT} # v1.15.2\n",
            f"      - uses: moonrepo/setup-rust@{COMMIT} # v1\n",
            f"      - uses: a/b@{COMMIT} # v1\n        with:\n          toolchain: stable\n",
            f"      - uses: a/b@{COMMIT} # v1\n        with:\n          channel: stable\n",
            f"      - uses: a/b@{COMMIT} # v1\n        with: {{channel: stable}}\n",
        ]:
            with self.subTest(text):
                self.assertEqual(len(new.compilers(text)[1]), 1)

    def test_a_step_folded_into_one_command_is_refused(self):
        for text in [
            "      - run: >-\n          rustup toolchain install\n          nightly\n",
            "      - run: >\n          cargo test\n",
            "      - run: rustup toolchain install\n          stable\n",
            "      - name: x\n        run: rustup toolchain install\n          stable\n",
        ]:
            with self.subTest(text):
                self.assertEqual(len(new.fetched(text)[1]), 1)
        for text in ["      - run: a\n      - run: b\n", "      - run: a\n        env:\n          B: c\n", "      - run: |\n          a\n", "        run: a\n        env:\n"]:
            with self.subTest(text):
                self.assertEqual(new.fetched(text)[1], [])

    def test_a_compiler_without_one_version_is_refused(self):
        for rest in ["", "        with:\n          targets: x\n          toolchain: 1.88.0\n", "        with: {toolchain: stable}\n", "        env:\n          toolchain: 1.88.0\n"]:
            with self.subTest(rest):
                self.assertTrue(new.compilers(self.USE + rest)[1])
        for name in ["1.100", "1.10", "stable", "nightly", "beta", "1", "1.88.0 # x", "${{ matrix.rust }}", '"stable"']:
            with self.subTest(name):
                self.assertEqual(len(new.compilers(self.USE + f"        with:\n          toolchain: {name}\n")[1]), 1)

    def test_a_step_asks_rustup_for_the_pinned_compiler_alone(self):
        for step in ["rustup toolchain install", "rustup toolchain install   # what rust-toolchain.toml names", "cargo test"]:
            self.assertEqual(new.fetched(f"      - run: {step}\n"), (set(), []), step)
        for step in [
            "rustup toolchain install stable",
            "rustup toolchain install && rustup update",
            "rustup update",
            "rustup default stable",
            "rustup override set nightly",
            "rustup.exe update",
            "rustup-init -y",
            "cargo +stable build",
            "cargo +$VERSION build",
            'cargo "$SELECTOR" build',
            "cargo ${{ matrix.selector }} build",
            "cargo-clippy +stable --version",
            "rust-analyzer +nightly --version",
            "cargo +${{ matrix.rust }} build",
            'cargo "+${VERSION}" build',
            "cargo  +stable build",
            'cargo "+stable" build',
            "~/.cargo/bin/cargo +stable build",
            "rustfmt +nightly --check x.rs",
            "rustdoc +nightly x.rs",
            "~/.cargo/bin/rustup default stable",
            "$HOME/.cargo/bin/rustup update stable",
            '"$CARGO_HOME/bin/rustup" update',
            "rustc +nightly x.rs",
            "RUSTUP_TOOLCHAIN=stable cargo build",
            "echo RUSTUP_TOOLCHAIN=stable >> $GITHUB_ENV",
        ]:
            with self.subTest(step):
                self.assertEqual(len(new.fetched(f"      - run: {step}\n")[1]), 1)
        self.assertEqual(len(new.fetched("    env:\n      RUSTUP_TOOLCHAIN: stable\n")[1]), 1)

    def test_the_compilers_of_the_files_are_read(self):
        files = {
            "rust-toolchain.toml": '[toolchain]\nchannel = "1.100.1"\ntargets = ["x"]\n',
            "fuzz/rust-toolchain.toml": '[toolchain]\nchannel = "nightly-2026-11-25"\n',
            "Cargo.toml": '[workspace.package]\nrust-version = "1.88"\n',
            "crates/a/Cargo.toml": '[package]\nrust-version = "1.90"\n',
            "crates/b/Cargo.toml": "[package]\nrust-version.workspace = true\n",
            "README.md": "x",
        }
        self.assertEqual(new.repository_compilers(list(files), files.get), ({"1.100.1", "nightly-2026-11-25", "1.88", "1.90"}, []))

    def test_files_that_name_no_one_compiler_are_refused(self):
        good = '[toolchain]\nchannel = "1.100.1"\n'
        for path, text in [
            ("rust-toolchain", "1.100.1"),
            ("fuzz/rust-toolchain", good),
            ("a/rust-toolchain.toml", '[toolchain]\nchannel = "stable"\n'),
            ("a/rust-toolchain.toml", '[toolchain]\npath = "x"\n'),
            ("a/rust-toolchain.toml", good + 'path = "x"\n'),
            ("a/rust-toolchain.toml", ""),
            ("a/rust-toolchain.toml", "[toolchain"),
            ("a/rust-toolchain.toml", '[toolchain]\nchannel = "1.100"\n'),
            ("a/Cargo.toml", '[package]\nrust-version = "stable"\n'),
            ("a/Cargo.toml", "[package]\nrust-version = 1.88\n"),
            # Read otherwise by CI, which reads the line.
            ("a/Cargo.toml", '[package]\nrust-version = "1.90"\n[workspace.package]\nrust-version = "1.88"\n'),
            ("a/Cargo.toml", "[package]\nrust-version = '1.88'\n"),
            ("a/Cargo.toml", '[package]\nrust-version = "1.88"\n[package.metadata.ci]\nrust-version = "1.101.0"\n'),
        ]:
            with self.subTest(path=path, text=text):
                files = {"rust-toolchain.toml": good, path: text}
                self.assertEqual(len(new.repository_compilers(list(files), files.get)[1]), 1)
        self.assertEqual(len(new.repository_compilers([], None)[1]), 1)

    def test_a_compiler_is_as_old_as_rusts_own_list_says(self):
        def rust(version, asked, now, said="1.101.0 (4fe83d837 2026-12-22)", date="2026-12-24"):
            def ask(url):
                self.assertEqual(url, f"https://static.rust-lang.org/dist/{asked}.toml")
                return f'manifest-version = "2"\ndate = "{date}"\n[pkg.rustc]\nversion = "{said}"\n'

            return new.rust_problem(version, now, ask)

        def at(*when):
            return datetime(*when, tzinfo=timezone.utc)

        nightly = ("nightly-2026-12-24", "2026-12-24/channel-rust-nightly")
        for version, asked, said in [("1.101.0", "channel-rust-1.101.0", "1.101.0 (x)"), ("1.101", "channel-rust-1.101", "1.101.0 (x)"), (*nightly, "1.103.0-nightly (x)")]:
            with self.subTest(version):
                # The day itself too: a repair may be taken on it.
                for now in [at(2026, 12, 24), at(2026, 12, 24, 12), at(2026, 12, 31, 23, 59, 59)]:
                    self.assertIsInstance(rust(version, asked, now, said), new.Young)
                self.assertIsNone(rust(version, asked, at(2027, 1, 1), said))
                early = rust(version, asked, at(2026, 12, 23, 23), said)
                self.assertIn("still to come", early)
                self.assertNotIsInstance(early, new.Young)
        for version in ["1.100.0", "1.10", "1.101.1"]:
            with self.assertRaises(ValueError):
                rust(version, f"channel-rust-{version}", at(2027, 1, 1))
        for said in ["1.101.0-nightly (x)", "1.101.0.1 (x)", "1.101.01 (x)"]:
            for version in ["1.101.0", "1.101"]:
                if (said, version) != ("1.101.01 (x)", "1.101"):
                    with self.subTest(said, version=version), self.assertRaises(ValueError):
                        rust(version, f"channel-rust-{version}", at(2027, 1, 1), said)
        for instead in [{"said": "1.101.0 (x)"}, {"said": "1.103.0-nightly (x)", "date": "2026-11-25"}, {"said": "1.103.0-beta.1 (x)"}]:
            with self.subTest(instead), self.assertRaises(ValueError):
                rust(*nightly, at(2027, 1, 1), **instead)


class Whole(unittest.TestCase):
    """What main() does with what the rest says, the network left out."""

    def said(self, **instead):
        old = {name: mock.Mock(return_value=[OLD]) for name in ["cargo_times", "release_times", "python_times"]}
        old |= {name: mock.Mock(return_value=None) for name in ["action_problem", "not_known", "rust_problem"]}
        # Not those of the file: a repair listed there is for the real run.
        old["exceptions"] = mock.Mock(return_value=set())
        out = io.StringIO()
        with mock.patch.multiple(new, **(old | instead)), contextlib.redirect_stdout(out):
            code = new.main()
        return code, out.getvalue()

    def test_nothing_is_said_of_what_is_old(self):
        code, said = self.said()
        self.assertEqual(code, 0, said)

    def test_the_age_of_each_compiler_is_asked(self):
        young = {"rust_problem": lambda version, now: new.Young("too young")}
        code, said = self.said(**young)
        self.assertEqual(code, 1)
        pinned = new.pinned_compiler((ROOT / "rust-toolchain.toml").read_text(encoding="utf-8"))
        nightly = new.pinned_compiler((ROOT / "fuzz/rust-toolchain.toml").read_text(encoding="utf-8"))
        for version in [pinned, nightly, "1.88", "1.90"]:
            self.assertIn(f"rust:{version}: too young", said)
        # And one that a workflow alone names.
        self.assertIn("rust:1.2.3: too young", self.said(**young, compilers=lambda text: ({"1.2.3"}, []))[1])

    def test_a_repair_that_is_listed_may_be_young_and_nothing_else(self):
        only = {"compilers": lambda text: ({"1.2.3"}, []), "exceptions": lambda text: {"rust:1.2.3"}}
        for why, code in [(new.Young("too young"), 0), ("nobody knows", 1)]:
            with self.subTest(why):
                self.assertEqual(self.said(**only, rust_problem=lambda version, now: why if version == "1.2.3" else None)[0], code)

    def test_what_is_refused_is_said(self):
        for name, instead in [("compilers", lambda text: (set(), ["refused so"])), ("fetched", lambda text, workflow: (set(), ["refused so"])), ("repository_compilers", lambda files, read: (set(), ["refused so"]))]:
            with self.subTest(name):
                code, said = self.said(**{name: instead})
                self.assertEqual(code, 1)
                self.assertIn("refused so", said)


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
        self.assertEqual(listed("rust:1.101.1", "CVE-2026-0001"), {"rust:1.101.1"})
        with self.assertRaises(ValueError):
            listed("rust:1.101.1", "PYSEC-2026-1")
        for name in ["1.101", "stable", "nightly"]:  # whatever is newest that day
            with self.assertRaises(ValueError):
                listed(f"rust:{name}")
        self.assertEqual(listed("cargo:tokio@1.55.1"), set())  # new-versions.mjs's
        with self.assertRaises(ValueError):
            listed("pypi:one@1.0", "because")
        new.exceptions((ROOT / new.EXCEPTIONS).read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()

"""The Release workflow stops where it should (#1963): steps of release.yml
that no dry run reaches, or that could hide a failure, run as they are written
there, with a stand-in for `gh` or af-mcp that fails.

Each step's script is taken from the workflow and run by the shell GitHub
gives it: `bash -e` where the step names none, which passes over a failure
inside a pipe, and `bash -eo pipefail` where it says `shell: bash`."""

import os
import shutil
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

WORKFLOW = Path(__file__).resolve().parents[1] / "workflows" / "release.yml"
BASH = shutil.which("bash")
COMMIT = "0123456789abcdef0123456789abcdef01234567"

EXISTING = "No release of the tag yet"
CHECKS = "CI and Security still passed"
PLUGIN = "af-mcp starts by the plugin's command"
ATTEST = "- uses: actions/attest-build-provenance@"


def step(name):
    """The step's script and the options its shell is started with."""
    lines = WORKFLOW.read_text(encoding="utf-8").splitlines()
    at = [i for i, line in enumerate(lines) if line.strip() == f"- name: {name}"]
    if len(at) != 1:
        raise AssertionError(f"{len(at)} steps named {name!r}")
    indent = len(lines[at[0]]) - len(lines[at[0]].lstrip())
    body = []
    for line in lines[at[0] + 1:]:
        if line.strip() and len(line) - len(line.lstrip()) <= indent:
            break
        body.append(line)
    keys = [line.strip() for line in body if len(line) - len(line.lstrip()) == indent + 2]
    run = next(i for i, line in enumerate(body) if line.strip() == "run: |")
    script = textwrap.dedent("\n".join(
        line for line in body[run + 1:] if not line.strip() or len(line) - len(line.lstrip()) > indent + 2))
    shells = [key for key in keys if key.startswith("shell:")]
    if shells not in ([], ["shell: bash"]):
        raise AssertionError(f"a shell this test does not know: {shells}")
    return script + "\n", ["-eo", "pipefail"] if shells else ["-e"]


@unittest.skipUnless(BASH, "needs bash")
class ReleaseWorkflow(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        (self.folder / "bin").mkdir()

    def program(self, path, script):
        file = self.folder / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text("#!/usr/bin/env bash\n" + script, encoding="utf-8", newline="\n")
        file.chmod(0o755)

    def run_step(self, name, **env):
        script, options = step(name)
        file = self.folder / "step.sh"
        file.write_text(script, encoding="utf-8", newline="\n")
        done = subprocess.run(
            [BASH, "--noprofile", "--norc", *options, file.as_posix()],
            env={**os.environ, "PATH": f"{self.folder / 'bin'}{os.pathsep}{os.environ['PATH']}",
                 "RUNNER_TEMP": self.folder.as_posix(), "GH_REPO": "a/b", "GITHUB_SHA": COMMIT,
                 "TAG": "1.2.3", "VERSION": "1.2.3", **env},
            capture_output=True, text=True, encoding="utf-8", timeout=60)
        return done.returncode, done.stdout + done.stderr

    # A release of the tag.

    def releases(self, *tags, status=0):
        said = "".join(f"echo '{tag}'\n" for tag in tags)
        self.program("bin/gh", f"{said}exit {status}\n")

    def test_goes_on_when_the_list_does_not_hold_the_tag(self):
        self.releases("1.2.2", "1.2.3-rc.1", "11.2.3", "1x2.3")
        self.assertEqual(self.run_step(EXISTING)[0], 0)

    def test_stops_at_a_release_or_a_draft_of_the_tag(self):
        self.releases("1.2.3", "1.2.2")
        code, said = self.run_step(EXISTING)
        self.assertNotEqual(code, 0)
        self.assertIn("is there already", said)

    def test_stops_when_the_releases_cannot_be_read(self):
        # The second as when a later page of the list fails.
        for tags in ([], ["1.2.2"]):
            with self.subTest(tags):
                self.releases(*tags, status=1)
                code, said = self.run_step(EXISTING)
                self.assertNotEqual(code, 0)
                self.assertIn("could not be read", said)

    def test_does_not_believe_an_empty_list(self):
        self.releases()
        self.assertNotEqual(self.run_step(EXISTING)[0], 0)

    # The commit's checks, looked at again.

    def checks(self, ci, security):
        def say(result):
            return "exit 1" if result is None else f"echo '{result}'"
        self.program("bin/gh", textwrap.dedent(f"""\
            case "$*" in
              *workflows/ci.yml/runs*head_sha={COMMIT}*) {say(ci)} ;;
              *workflows/security.yml/runs*head_sha={COMMIT}*) {say(security)} ;;
              *) echo "asked for $*" >&2; exit 2 ;;
            esac
            """))

    def test_goes_on_when_both_still_passed(self):
        self.checks("completed/success", "completed/success")
        self.assertEqual(self.run_step(CHECKS)[0], 0)

    def test_stops_unless_both_still_passed(self):
        good = "completed/success"
        for other in ("completed/failure", "completed/cancelled", "in_progress/null", "queued/null", "none", "", None):
            for pair in ((other, good), (good, other)):
                with self.subTest(pair):
                    self.checks(*pair)
                    code, said = self.run_step(CHECKS)
                    self.assertNotEqual(code, 0)
                    self.assertIn("::error::", said)

    def test_both_are_looked_at_before_anything_is_attested(self):
        lines = [line.strip() for line in WORKFLOW.read_text(encoding="utf-8").splitlines()]
        attest = [i for i, line in enumerate(lines) if line.startswith(ATTEST)]
        self.assertEqual(len(attest), 1)
        # The checks last, so that nothing slow is between them and it.
        steps = [line for line in lines[:attest[0]] if line.startswith("- ")]
        self.assertEqual(steps[-1], f"- name: {CHECKS}")
        self.assertIn(f"- name: {EXISTING}", steps)

    # af-mcp started by the plugin's command.

    ANSWER = """echo '{"jsonrpc":"2.0","id":1,"result":{"serverInfo":{"name":"af-mcp","version":"%s"}}}'\n"""

    def af_mcp(self, script):
        self.program("plugins/plugins/assurance-forge/server/af-mcp", script)

    @unittest.skipUnless(shutil.which("jq"), "needs jq")
    def test_af_mcp_that_answers_and_ends_passes(self):
        self.af_mcp("cat > /dev/null\n" + self.ANSWER % "1.2.3")
        self.assertEqual(self.run_step(PLUGIN), (0, "af-mcp 1.2.3\n"))

    @unittest.skipUnless(shutil.which("jq"), "needs jq")
    def test_af_mcp_that_answers_and_then_fails_does_not_pass(self):
        self.program("bin/timeout", 'shift\n"$@" &\nwait $! || exit\nexit "${LATE:-0}"\n')
        for script, env in (
            (self.ANSWER % "1.2.3" + "exit 3\n", {}),
            (self.ANSWER % "1.2.3" + "kill -SEGV $$\n", {}),
            # As `timeout` ends one that hangs.
            (self.ANSWER % "1.2.3", {"LATE": "124"}),
            (self.ANSWER % "1.2.2", {}),
            ("exit 0\n", {}),
        ):
            with self.subTest(script=script, env=env):
                self.af_mcp(script)
                self.assertNotEqual(self.run_step(PLUGIN, **env)[0], 0)


if __name__ == "__main__":
    unittest.main()

"""The Release workflow stops where it should (#1963): steps of release.yml
that no dry run reaches, or that could hide a failure, run as they are written
there, with a stand-in for `gh` or af-mcp that fails.

Each step's script is taken from the workflow and run by the shell GitHub
gives it: `bash -e` where the step names none, which passes over a failure
inside a pipe, and `bash -eo pipefail` where it says `shell: bash`. The
stand-in for `gh` answers as GitHub does, unfiltered, and puts that through the
step's own `--jq`. What it is asked must be the whole question."""

import json
import os
import shutil
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

WORKFLOW = Path(__file__).resolve().parents[1] / "workflows" / "release.yml"
BASH = shutil.which("bash")
JQ = shutil.which("jq")
COMMIT = "0123456789abcdef0123456789abcdef01234567"

EXISTING = "No release of the tag yet"
CHECKS = "CI and Security still passed"
HOLDS = "The release holds every file"
PLUGIN = "af-mcp starts by the plugin's command"
ATTEST = "- uses: actions/attest-build-provenance@"


def job(name):
    """The lines of a job, without its name's."""
    lines = WORKFLOW.read_text(encoding="utf-8").splitlines()
    start = lines.index(f"  {name}:") + 1
    end = next((i for i in range(start, len(lines))
                if lines[i].startswith("  ") and lines[i][2:3] not in (" ", "#", "")), len(lines))
    return lines[start:end]


def step(name):
    """The step's script and the options its shell is started with. A step with
    another key than these is refused: with `if` it may not run, and with
    `continue-on-error` its failure stops nothing."""
    lines = job("plugins" if name == PLUGIN else "release")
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
    named = {key.split(":")[0] for key in keys if not key.startswith("#")}
    if not named <= {"shell", "working-directory", "run"}:
        raise AssertionError(f"{name}: {named}")
    run = next(i for i, line in enumerate(body) if line.strip() == "run: |")
    script = textwrap.dedent("\n".join(
        line for line in body[run + 1:] if not line.strip() or len(line) - len(line.lstrip()) > indent + 2))
    shells = [key for key in keys if key.startswith("shell:")]
    if shells not in ([], ["shell: bash"]):
        raise AssertionError(f"a shell this test does not know: {shells}")
    return script + "\n", ["-eo", "pipefail"] if shells else ["-e"]


@unittest.skipUnless(BASH and JQ, "needs bash and jq")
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

    def run_step(self, name, folder=None, **env):
        script, options = step(name)
        file = self.folder / "step.sh"
        file.write_text(script, encoding="utf-8", newline="\n")
        done = subprocess.run(
            [BASH, "--noprofile", "--norc", *options, file.as_posix()], cwd=folder,
            env={**os.environ, "PATH": f"{self.folder / 'bin'}{os.pathsep}{os.environ['PATH']}",
                 "RUNNER_TEMP": self.folder.as_posix(), "GH_REPO": "a/b", "GITHUB_SHA": COMMIT,
                 "TAG": "1.2.3", "VERSION": "1.2.3", **env},
            capture_output=True, text=True, encoding="utf-8", timeout=60)
        return done.returncode, done.stdout + done.stderr

    def gh(self, answers):
        """A `gh` that answers each question (its arguments but for the filter)
        with pages of JSON through the filter it is given, and then ends with a
        status; any other question fails."""
        cases = []
        for at, (question, (pages, status)) in enumerate(answers.items()):
            (self.folder / f"answer{at}").write_text(
                "\n".join(page if isinstance(page, str) else json.dumps(page) for page in pages), encoding="utf-8")
            cases.append(f"  '{question}') jq -r \"$filter\" \"$RUNNER_TEMP/answer{at}\" | tr -d '\\r'; exit {status} ;;")
        self.program("bin/gh", "\n".join([
            'asked=()', 'while [ $# -gt 0 ]; do',
            '  if [ "$1" = --jq ]; then filter=$2; shift 2; else asked+=("$1"); shift; fi',
            'done', 'case "${asked[*]}" in', *cases, '  *) echo "asked for ${asked[*]}" >&2; exit 2 ;;', 'esac', '']))

    # A release of the tag.

    def releases(self, *pages, status=0):
        """The pages of the list: each a list of tags, a draft's with a `*`."""
        self.gh({"api --paginate repos/a/b/releases?per_page=100": (
            [[{"tag_name": tag.rstrip("*"), "draft": tag.endswith("*")} for tag in page] for page in pages], status)})

    def test_goes_on_when_the_list_does_not_hold_the_tag(self):
        self.releases(["1.2.2", "1.2.3-rc.1", "11.2.3"], ["1x2.3", "1.2.33*"])
        self.assertEqual(self.run_step(EXISTING), (0, ""))

    def test_stops_at_a_release_or_a_draft_of_the_tag(self):
        for pages in ([["1.2.3", "1.2.2"]], [["1.2.3*", "1.2.2"]], [["1.2.2"], ["1.2.1", "1.2.3*"]]):
            with self.subTest(pages):
                self.releases(*pages)
                code, said = self.run_step(EXISTING)
                self.assertNotEqual(code, 0)
                self.assertIn("is there already", said)

    def test_stops_when_the_releases_cannot_be_read(self):
        # The second as when a later page of the list fails.
        for pages in ([], [["1.2.2"]]):
            with self.subTest(pages):
                self.releases(*pages, status=1)
                code, said = self.run_step(EXISTING)
                self.assertNotEqual(code, 0)
                self.assertIn("could not be read", said)

    def test_does_not_believe_an_empty_list(self):
        self.releases([])
        self.assertNotEqual(self.run_step(EXISTING)[0], 0)

    def test_stops_when_the_tag_is_not_the_version(self):
        self.releases(["1.2.2"])
        self.assertNotEqual(self.run_step(EXISTING, VERSION="1.2.4")[0], 0)

    # The commit's checks, looked at again.

    GOOD = ([("completed", "success")], 0)

    def checks(self, ci, security):
        """What GitHub has of each workflow's runs, the newest first."""
        self.gh({
            f"api repos/a/b/actions/workflows/{workflow}/runs?head_sha={COMMIT}&branch=main&event=push&per_page=1": (
                [{"workflow_runs": [{"status": status, "conclusion": conclusion} for status, conclusion in runs]}], code)
            for workflow, (runs, code) in (("ci.yml", ci), ("security.yml", security))})

    def test_goes_on_when_both_still_passed(self):
        self.checks(self.GOOD, self.GOOD)
        self.assertEqual(self.run_step(CHECKS)[0], 0)

    def test_stops_unless_both_still_passed(self):
        for other in (
            ([("completed", "failure")], 0), ([("completed", "cancelled")], 0),
            ([("in_progress", None)], 0), ([("queued", None)], 0), ([], 0),
            # An older run that passed says nothing of the newest.
            ([("completed", "failure"), ("completed", "success")], 0),
            # Said, and then failed.
            ([("completed", "success")], 1),
        ):
            for pair in ((other, self.GOOD), (self.GOOD, other)):
                with self.subTest(pair):
                    self.checks(*pair)
                    code, said = self.run_step(CHECKS)
                    self.assertNotEqual(code, 0)
                    self.assertIn("::error::", said)

    def test_both_are_looked_at_before_anything_is_attested(self):
        lines = job("release")
        attest = [i for i, line in enumerate(lines) if line.strip().startswith(ATTEST)]
        self.assertEqual(len(attest), 1)
        # The checks last, so that nothing slow is between them and it.
        steps = [line.strip() for line in lines[:attest[0]] if line.startswith("      - ")]
        self.assertEqual(steps[-1], f"- name: {CHECKS}")
        self.assertIn(f"- name: {EXISTING}", steps)
        # After a step that failed, the attestation is not made.
        after = next(i for i, line in enumerate(lines) if i > attest[0] and line.startswith("      - "))
        self.assertEqual([line.strip().split(":")[0] for line in lines[attest[0]:after]],
                         ["- uses", "with", "subject-path"])
        self.assertTrue(any(line.strip().startswith("actions: read") for line in lines))

    # The files the draft holds.

    def test_the_draft_must_be_read_and_hold_the_files(self):
        folder = self.folder / "release"
        folder.mkdir()
        for name in ("one.deb", "SHA256SUMS"):
            (folder / name).write_text("", encoding="utf-8")
        both = {"assets": [{"name": "one.deb"}, {"name": "SHA256SUMS"}]}
        for assets, status, passes in ((both, 0, True), (both, 1, False), ({"assets": both["assets"][:1]}, 0, False)):
            with self.subTest(assets=assets, status=status):
                self.gh({"release view 1.2.3 --json assets": ([assets], status)})
                self.assertEqual(self.run_step(HOLDS, folder)[0] == 0, passes)

    # af-mcp started by the plugin's command.

    ANSWER = """echo '{"jsonrpc":"2.0","id":1,"result":{"serverInfo":{"name":"af-mcp","version":"%s"}}}'\n"""

    def af_mcp(self, script):
        self.program("plugins/plugins/assurance-forge/server/af-mcp", script)

    def test_af_mcp_that_answers_and_ends_passes(self):
        self.af_mcp("cat > /dev/null\n" + self.ANSWER % "1.2.3")
        self.assertEqual(self.run_step(PLUGIN), (0, "af-mcp 1.2.3\n"))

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

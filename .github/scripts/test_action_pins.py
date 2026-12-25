"""The rules of action_pins.py, without the network."""

import unittest

from action_pins import pins, problem, tags

OURS = "3d3c42e5aac5ba805825da76410c181273ba90b1"
FORKS = "1111111111111111111111111111111111111111"
TAG = "2222222222222222222222222222222222222222"


def said(pin):
    return problem(
        pin,
        lambda repository: {"v7.0.1": OURS, "v7": OURS} if repository == "actions/checkout" else {},
        lambda repository, branch: {OURS},
    )


class Pins(unittest.TestCase):
    def test_the_forms_written_here_are_read(self):
        found, refused = pins(
            f"      - uses: actions/checkout@{OURS} # v7.0.1\n"
            f"        uses: github/codeql-action/init@{OURS} # v4.39.7\n"
            f"      - uses: dtolnay/rust-toolchain@{OURS} # master\n"
            "    uses: ./.github/workflows/own.yml\n"
            "      # what this job uses, and why\n"
            "      - run: '[ \"$A\" != \"\\n\" ] || echo \"::error::no\"'\n"
            "      - run: echo reuses, uses-this\n"
        )
        self.assertEqual(refused, [])
        self.assertEqual(found, {
            ("actions/checkout", OURS, "v7.0.1"),
            ("github/codeql-action", OURS, "v4.39.7"),
            ("dtolnay/rust-toolchain", OURS, "master"),
        })

    def test_any_other_form_is_refused(self):
        for line in [
            f"- uses: actions/checkout@{OURS}",  # which version is not said
            f"- uses: actions/checkout@{OURS} # v7",  # a tag that moves
            f"- uses: actions/checkout@{OURS} # v7.0.1 or so",
            f"- uses: actions/checkout@{OURS[:7]} # v7.0.1",
            f"- uses: actions/checkout@{OURS}#v7.0.1",
            "- uses: actions/checkout@v7.0.1",
            "- uses: docker://alpine:3.22",
            "- uses: ./.github/actions/own",
            "- uses: ./.github/workflows/../actions/own",
            f"- uses: actions/..@{OURS} # v7.0.1",
            "- uses: >-",
            "- uses : a/b@v1",
            "- {uses: a/b@v1}",
            "- 'uses': a/b@v1",
            "- ? uses",
            "- &key uses",
            '- "\\u0075ses": a/b@v1',
            '- ? "us\\',
            '- {name: "a #b", uses: a/b@v1}',
            '  # b", uses: a/b@v1}',  # the end of a text begun on the line before
            "- *step : a/b@v1",  # an alias of a text spelt over two lines
            "- *step: a/b@v1",
            "- {*step : a/b@v1}",
            """  # 3", "${{ 'uses' }}": a/b@v1}""",
            "    uses: ./.github/workflows/build",  # a folder with an action
            "- uses: ./.github/workflows/own.yml",  # a step's: checked out there
            "        uses: ./.github/workflows/own.yml",
            "# a comment\u2028- uses: a/b@v1",  # YAML may end a line there
            "# a comment\r- uses: a/b@v1",
        ]:
            with self.subTest(line):
                found, refused = pins(line)
                self.assertEqual(len(refused), 1, found)
                self.assertEqual(found, set())


class Tags(unittest.TestCase):
    def test_an_annotated_tag_is_the_commit_it_names(self):
        listing = f"{TAG}\trefs/tags/v7.0.1\n{OURS}\trefs/tags/v7.0.1^{{}}\n{FORKS}\trefs/tags/v7.0.0\n"
        self.assertEqual(tags(listing), {"v7.0.1": OURS, "v7.0.0": FORKS})


class Problems(unittest.TestCase):
    def test_the_projects_own_commit_passes(self):
        self.assertIsNone(said(("actions/checkout", OURS, "v7.0.1")))
        self.assertIsNone(said(("dtolnay/rust-toolchain", OURS, "master")))

    def test_a_forks_commit_fails(self):
        self.assertIn("is " + OURS, said(("actions/checkout", FORKS, "v7.0.1")))
        self.assertIn("not on master", said(("dtolnay/rust-toolchain", FORKS, "master")))

    def test_a_version_or_branch_that_is_not_the_one_fails(self):
        self.assertIn("no version v7.0.2", said(("actions/checkout", OURS, "v7.0.2")))
        self.assertIn("not a version", said(("actions/checkout", OURS, "main")))
        self.assertIn("not master", said(("dtolnay/rust-toolchain", OURS, "v1.0.0")))


if __name__ == "__main__":
    unittest.main()

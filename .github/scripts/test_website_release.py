"""The public download check, without contacting GitHub or the website."""

import io
import json
import os
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))

import website_release as check  # noqa: E402

PUBLISHED = datetime(2026, 12, 27, 15, 24, 47, tzinfo=timezone.utc)
DAY = timedelta(days=1)
LATEST = {"tag_name": "0.9.0", "published_at": PUBLISHED.isoformat(), "draft": False}


def download(version, package="linux-x86_64.deb"):
    return f'<a href="https://github.com/lasrod/assurance-forge/releases/download/{version}/assurance-forge-{version}-{package}">Download</a>'


class WebsiteRelease(unittest.TestCase):
    def setUp(self):
        self.enterContext(redirect_stderr(io.StringIO()))

    def test_only_the_projects_package_links_count(self):
        old = download("0.6.0")
        page = (old.replace("lasrod", "someone") + "<!--" + old + "-->"
                + '<a href="https://github.com/lasrod/assurance-forge/releases/tag/0.8.0">Notes</a>'
                + download("0.9.0") + download("0.9.0", "windows-x86_64-connect-setup.exe"))
        self.assertEqual(check.offered(page), {"0.9.0"})

    def test_one_old_link_is_enough_at_24_hours(self):
        page = download("0.9.0") + download("0.6.0", "macos-aarch64-connect.dmg")
        self.assertIsNone(check.overdue([LATEST], page, PUBLISHED + DAY - timedelta(seconds=1)))
        self.assertEqual(check.overdue([LATEST], page, PUBLISHED + DAY), "0.9.0")
        self.assertIsNone(check.overdue([LATEST], download("0.9.0"), PUBLISHED + DAY))

    def test_publication_time_counts_even_for_a_prerelease(self):
        newer = dict(LATEST, tag_name="0.10.0-beta.1", prerelease=True,
                     published_at="2026-12-28T15:24:47Z")
        draft = dict(LATEST, tag_name="1.0.0", draft=True, published_at=None)
        releases = [draft, LATEST, newer]
        self.assertIsNone(check.overdue(releases, download("0.9.0"), PUBLISHED + DAY))
        self.assertEqual(check.overdue(releases, download("0.9.0"), PUBLISHED + 2 * DAY), "0.10.0-beta.1")

    def test_a_newer_release_does_not_start_the_day_again(self):
        releases = [dict(LATEST, tag_name=tag, published_at=(PUBLISHED + hours * timedelta(hours=1)).isoformat())
                    for tag, hours in [("0.9.0", 40), ("0.8.0", 20), ("0.7.0", 0), ("0.6.0", -48)]]
        self.assertIsNone(check.overdue(releases[1:], download("0.6.0"), PUBLISHED + timedelta(hours=23)))
        self.assertEqual(check.overdue(releases, download("0.6.0"), PUBLISHED + timedelta(hours=41)), "0.9.0")
        self.assertIsNone(check.overdue(releases, download("0.8.0"), PUBLISHED + timedelta(hours=41)))

    def test_unreadable_data_never_passes_as_current(self):
        with self.assertRaises(ValueError):
            check.overdue([], download("0.9.0"), PUBLISHED + DAY)
        for page in ["<html>Unavailable</html>", download("0.9.0") + download("bad"),
                     download("0.9.0").replace("forge-0.9.0", "forge-0.6.0")]:
            with self.subTest(page=page), self.assertRaises(ValueError):
                check.overdue([LATEST], page, PUBLISHED + DAY)

    def test_a_tag_cannot_inject_workflow_outputs(self):
        with self.assertRaises(ValueError):
            check.overdue([dict(LATEST, tag_name="0.9.0\nother=value")], download("0.6.0"), PUBLISHED + DAY)

    def test_each_read_gives_a_name_and_only_github_gets_the_token(self):
        for url, token in [(check.SITE, None), (check.RELEASES + "?per_page=100&page=1", "Bearer t")]:
            with self.subTest(url=url), patch.dict(os.environ, {"GH_TOKEN": "t"}), \
                    patch.object(check, "urlopen", return_value=io.BytesIO(b"read")) as opened:
                self.assertEqual(check.read(url), "read")
                request = opened.call_args.args[0]
                self.assertEqual(request.get_header("User-agent"), check.NAME)
                self.assertEqual(request.get_header("Authorization"), token)

    def test_a_late_publication_on_a_later_page_reaches_the_reporting_job(self):
        older = dict(LATEST, published_at="2020-01-01T00:00:00Z", tag_name="0.1.0")
        newest = dict(LATEST, published_at="2020-01-02T00:00:00Z", tag_name="0.2.0")
        for version, output in [("0.1.0", "0.2.0\n"), ("0.2.0", "")]:
            responses = [json.dumps([older] * 100), json.dumps([newest]), download(version)]
            with patch.object(check, "read", side_effect=responses) as read, redirect_stdout(io.StringIO()) as out:
                check.main()
                self.assertEqual(out.getvalue(), output)
                self.assertTrue(read.call_args_list[1].args[0].endswith("page=2"))
                self.assertEqual(read.call_args.args, (check.SITE,))

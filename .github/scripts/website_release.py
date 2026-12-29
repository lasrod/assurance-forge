"""Compare the public website's download links with the newest publication.

The site renders its package links into the home page at build time. Read
only links, never execute page scripts. Both are public. The workflow's own
token, where there is one, goes to GitHub alone: without it GitHub counts the
reads of every job that shares the runner's address together.
"""

import json
import os
import re
import sys
from datetime import datetime, timedelta, timezone
from html.parser import HTMLParser
from urllib.parse import urlsplit
from urllib.request import Request, urlopen

SITE = "https://www.assurance-forge.com/"
RELEASES = "https://api.github.com/repos/lasrod/assurance-forge/releases"
DOWNLOAD = "https://github.com/lasrod/assurance-forge/releases/download/"
# The website refuses Python's own name (403), and any name is enough.
NAME = "assurance-forge-website-check"
VERSION = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.-]+)?")


class Downloads(HTMLParser):
    def __init__(self):
        super().__init__()
        self.versions = set()

    def handle_starttag(self, tag, attrs):
        if tag != "a":
            return
        href = (dict(attrs).get("href") or "").strip()
        if not href.startswith(DOWNLOAD):
            return
        version, _, name = urlsplit(href[len(DOWNLOAD):]).path.partition("/")
        if not name.startswith("assurance-forge-"):
            return
        if not VERSION.fullmatch(version) or not name.startswith(f"assurance-forge-{version}-"):
            raise ValueError("Unexpected package link on the website")
        self.versions.add(version)


def offered(page: str) -> set[str]:
    parser = Downloads()
    parser.feed(page)
    parser.close()
    if not parser.versions:
        raise ValueError("No Assurance Forge package links on the website")
    return parser.versions


def overdue(releases: list[dict], page: str, now: datetime) -> str | None:
    # GitHub's /latest skips prereleases. The site offers those too.
    published = sorted(
        (datetime.fromisoformat(item["published_at"].replace("Z", "+00:00")), item["tag_name"])
        for item in releases if not item["draft"]
    )
    if not published:
        raise ValueError("No published release")
    latest, version = published[-1]
    if not VERSION.fullmatch(version):
        raise ValueError("Unexpected release tag")
    versions = offered(page)
    print(f"Published {version} at {latest.isoformat()}, website offers {sorted(versions)}", file=sys.stderr)
    if versions == {version}:
        return None
    # Behind since the first release after the oldest one offered: counted
    # from the newest, each release would start the day again.
    oldest = min((time for time, tag in published if tag in versions), default=latest)
    since = next((time for time, _ in published if time > oldest), latest)
    return version if now >= since + timedelta(days=1) else None


def read(url: str) -> str:
    headers = {"User-Agent": NAME}
    token = os.environ.get("GH_TOKEN")
    if token and url.startswith(RELEASES + "?"):
        headers["Authorization"] = f"Bearer {token}"
    with urlopen(Request(url, headers=headers), timeout=30) as response:
        limit = 8 * 1024 * 1024
        data = response.read(limit + 1)
        if len(data) > limit:
            raise ValueError("Response exceeds 8 MiB")
        return data.decode("utf-8")


def main():
    releases = []
    while True:
        batch = json.loads(read(f"{RELEASES}?per_page=100&page={len(releases) // 100 + 1}"))
        releases.extend(batch)
        if len(batch) < 100:
            break
    page = read(SITE)
    version = overdue(releases, page, datetime.now(timezone.utc))
    # Only a validated release tag goes to the reporting job.
    if version:
        print(version)


if __name__ == "__main__":
    main()

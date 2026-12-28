"""Compare the public website's download links with the newest publication.

The site renders its package links into the home page at build time. Read
only links, never execute page scripts. No token is needed for either read.
"""

import json
import re
import sys
from datetime import datetime, timedelta, timezone
from html.parser import HTMLParser
from urllib.parse import urlsplit
from urllib.request import urlopen

SITE = "https://www.assurance-forge.com/"
RELEASES = "https://api.github.com/repos/lasrod/assurance-forge/releases"
DOWNLOAD = "https://github.com/lasrod/assurance-forge/releases/download/"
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
    published, version = max(
        (datetime.fromisoformat(item["published_at"].replace("Z", "+00:00")), item["tag_name"])
        for item in releases if not item["draft"]
    )
    if not VERSION.fullmatch(version):
        raise ValueError("Unexpected release tag")
    versions = offered(page)
    print(f"Published {version} at {published.isoformat()}, website offers {sorted(versions)}", file=sys.stderr)
    if versions != {version} and now >= published + timedelta(days=1):
        return version
    return None


def read(url: str) -> str:
    with urlopen(url, timeout=30) as response:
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

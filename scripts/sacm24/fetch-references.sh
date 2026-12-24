#!/usr/bin/env bash
# Fetches OMG's documents that docs/standards/sacm-2.4-beta1-impact.md
# describes, into target/sacm-references (or the folder given), and checks
# each against the hash of the copy read. None of them is committed: they are
# OMG's. No build reads them.
#
#   bash scripts/sacm24/fetch-references.sh [<folder>]
#
# A beta can be replaced in place. A file that differs fails the script: the
# pages then describe something else than what OMG publishes.
set -euo pipefail

cd "$(dirname "$0")/../.."
dest="${1:-target/sacm-references}"
mkdir -p "$dest"

fetch() {
  local file="$1" url="$2"
  if [ -s "$dest/$file" ]; then
    echo "already here: $file"
    return
  fi
  # omg.org answers curl's own user agent with an error page. Written beside
  # the name first, so a download cut short is not taken for the file.
  curl --location --fail --silent --show-error --user-agent "Mozilla/5.0" --output "$dest/$file.part" "$url"
  mv "$dest/$file.part" "$dest/$file"
  echo "fetched: $file"
}

fetch SACM-2.4-beta1-ptc-26-06-34.pdf "https://www.omg.org/spec/SACM/2.4/Beta1/PDF"
fetch SACM-2.4-beta1-changebar-ptc-26-06-35.pdf "https://www.omg.org/spec/SACM/2.4/Beta1/PDF/changebar"
fetch SACM-2.4-beta1-metamodel-ptc-26-05-28.xml "https://www.omg.org/spec/SACM/20260504/SACM2.4_Metamodel.xml"
fetch SACM-2.4-beta1-uml-profile-ptc-26-05-21.xml "https://www.omg.org/cgi-bin/doc?ptc/26-05-21.xml"
# SACM 2.3's model, which the beta's is compared with.
fetch SACM-2.3-ptc-22-03-13.xml "https://www.omg.org/spec/SACM/20220301/SACM.xml"

# The beta's as downloaded on 2 October 2026, SACM 2.3's on 24 December 2026.
cat > "$dest/SHA256SUMS" <<'SUMS'
25f32d1cd4bf32dfa9c92c7c1840e1a113b1e91c0e97252f6551878c39997ff5  SACM-2.4-beta1-ptc-26-06-34.pdf
6840a0f67104d07997168d07079c0e168f5ac65ef5fa1779eccb9ebef1fe5f96  SACM-2.4-beta1-changebar-ptc-26-06-35.pdf
0581dfa0b9dfaf17ff0f6c63b74f8e7a8396bea03f315e1334e94f23db110830  SACM-2.4-beta1-metamodel-ptc-26-05-28.xml
9149a0414628e1b70c1f7c2235f5180c64e7a144601eb2ae78d539681918838b  SACM-2.4-beta1-uml-profile-ptc-26-05-21.xml
4bc12020fe38018fe24d39e56ec04f2fc9190fe7cf1161d85452fda5f3fbeb1e  SACM-2.3-ptc-22-03-13.xml
SUMS

if command -v sha256sum >/dev/null 2>&1; then
  sums=(sha256sum)
else
  sums=(shasum -a 256)
fi
if ! (cd "$dest" && "${sums[@]}" --check --quiet SHA256SUMS); then
  echo "error: a file above is not the copy docs/standards/sacm-2.4-beta1-impact.md describes." >&2
  echo "       OMG may have published it anew: read the difference before relying on the page." >&2
  exit 1
fi
echo "all as described, in $dest"

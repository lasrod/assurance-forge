#!/bin/sh
# The staged site (site.mjs stage) as one file, for the Web application and
# the Release workflows: the same bytes for the same commit, its entries
# sorted, owned by no one and dated by the commit. Refused when the folder
# holds more than what is deployed.
#
#   sh deploy/web/pack.sh <staged site> <out.tar.gz>
set -eu
site=${1:?usage: sh deploy/web/pack.sh <staged site> <out.tar.gz>}
out=${2:?usage: sh deploy/web/pack.sh <staged site> <out.tar.gz>}
extra=$(ls -A "$site" | grep -vxE 'public|wrangler\.jsonc|package\.json|pnpm-lock\.yaml|site\.mjs' || true)
if [ -n "$extra" ]; then
  echo "::error::the staged site holds more than it deploys: $extra" >&2
  exit 1
fi
stamp=$(git show -s --format=%ct HEAD)
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$stamp" -C "$site" -cf "$out.tar" .
gzip -n -9 < "$out.tar" > "$out"
rm "$out.tar"

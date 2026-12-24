#!/usr/bin/env bash
# The macOS disk image on a CI runner (#793, #1041): mounted read-only, the
# application looked through (af-mcp beside it in Contents/MacOS, the
# bundle and the plugin in Contents/Resources/agents, the notices), both
# copies of af-mcp asked to initialize, its signature verified (ad hoc: no
# certificate, #793), and unmounted. The Release workflow runs it on the
# .dmg it releases.
#
#   macos-dmg-check.sh <package.dmg> [connect]
#
# `connect`: the image is Assurance Forge Connect's (#1621), which has
# af-mcp and the licence texts, and neither the bundle nor the plugin.

set -euo pipefail
if [ -z "${GITHUB_ACTIONS:-}" ]; then
  echo 'this runs on a CI runner only' >&2
  exit 1
fi

dmg=${1:?a .dmg}
product='Assurance Forge'
if [ "${2:-}" = connect ]; then product='Assurance Forge Connect'; fi
workspace=${GITHUB_WORKSPACE:?}
mount="${RUNNER_TEMP:?}/af-dmg"
init='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"ci","version":"0"}}}'

fail() {
  echo "::error title=macOS package::$*" >&2
  exit 1
}

answers() {
  local answer
  answer=$(printf '%s\n' "$init" | "$1" --allow "$workspace/testdata/sacm") || fail "$1 did not answer initialize"
  # Not through head: under pipefail, echo cut off by it would fail the check.
  printf '%s\n' "${answer:0:300}"
  grep -qF '"serverInfo":{"name":"af-mcp"' <<< "$answer" || fail "$1 did not answer initialize"
}

echo "-- $(basename "$dmg"): $(stat -f %z "$dmg") bytes"
hdiutil verify "$dmg"
mkdir -p "$mount"
hdiutil attach -readonly -nobrowse -mountpoint "$mount" "$dmg"
trap 'hdiutil detach "$mount" -force > /dev/null || true' EXIT

app="$mount/$product.app"
[ -d "$app" ] || fail "the image holds no $product.app: $(ls "$mount")"
ls -l "$mount" "$app/Contents/MacOS" "$app/Contents/Resources"
resources="$app/Contents/Resources"
programs=("$app/Contents/MacOS/af-mcp")
files=("$resources/LICENSE.md" "$resources/THIRD-PARTY-NOTICES.md")
if [ "${2:-}" = connect ]; then
  files+=("$resources/THIRD-PARTY-LICENCES.txt")
else
  ls -l "$resources/agents"
  programs+=("$resources/agents/claude-code/plugins/assurance-forge/server/af-mcp")
  files+=("$resources/agents/claude-code/.claude-plugin/marketplace.json")
  compgen -G "$resources/agents/*.mcpb" > /dev/null || fail 'no bundle in Contents/Resources/agents'
fi
for program in "${programs[@]}"; do
  [ -x "$program" ] || fail "$program is not there or not executable"
done
for file in "${files[@]}"; do
  [ -f "$file" ] || fail "$file is not there"
done
for program in "${programs[@]}"; do answers "$program"; done

# Signed ad hoc as a whole, so the bundle is sealed: Gatekeeper then offers
# Open Anyway, where an unsealed one on Apple silicon is called damaged.
codesign --verify --deep --strict --verbose=2 "$app" || fail 'the application does not verify'
codesign --display --verbose=2 "$app" 2>&1 | tee "$RUNNER_TEMP/codesign.txt"
grep -qx 'Signature=adhoc' "$RUNNER_TEMP/codesign.txt" || fail 'the application is not signed ad hoc'
echo 'the .dmg holds what it should, and its application verifies'

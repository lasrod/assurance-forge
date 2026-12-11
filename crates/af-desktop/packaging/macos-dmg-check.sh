#!/usr/bin/env bash
# The macOS disk image on a CI runner (#793, #1041): mounted read-only, the
# application looked through (af-mcp beside it in Contents/MacOS, the
# bundle and the plugin in Contents/Resources/agents, the notices), both
# copies of af-mcp asked to initialize, its signature verified (ad hoc: no
# certificate, #793), and unmounted. The Release workflow runs it on the
# .dmg it releases.
#
#   macos-dmg-check.sh <package.dmg>

set -euo pipefail
if [ -z "${GITHUB_ACTIONS:-}" ]; then
  echo 'this runs on a CI runner only' >&2
  exit 1
fi

dmg=${1:?a .dmg}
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

app="$mount/Assurance Forge.app"
[ -d "$app" ] || fail "the image holds no Assurance Forge.app: $(ls "$mount")"
ls -l "$mount" "$app/Contents/MacOS" "$app/Contents/Resources" "$app/Contents/Resources/agents"
for program in "$app/Contents/MacOS/af-mcp" "$app/Contents/Resources/agents/claude-code/plugins/assurance-forge/server/af-mcp"; do
  [ -x "$program" ] || fail "$program is not there or not executable"
done
for file in "$app/Contents/Resources/agents/claude-code/.claude-plugin/marketplace.json" \
  "$app/Contents/Resources/LICENSE.md" "$app/Contents/Resources/THIRD-PARTY-NOTICES.md"; do
  [ -f "$file" ] || fail "$file is not there"
done
compgen -G "$app/Contents/Resources/agents/*.mcpb" > /dev/null || fail 'no bundle in Contents/Resources/agents'
answers "$app/Contents/MacOS/af-mcp"
answers "$app/Contents/Resources/agents/claude-code/plugins/assurance-forge/server/af-mcp"

# Signed ad hoc as a whole, so the bundle is sealed: Gatekeeper then offers
# Open Anyway, where an unsealed one on Apple silicon is called damaged.
codesign --verify --deep --strict --verbose=2 "$app" || fail 'the application does not verify'
codesign --display --verbose=2 "$app" 2>&1 | tee "$RUNNER_TEMP/codesign.txt"
grep -qx 'Signature=adhoc' "$RUNNER_TEMP/codesign.txt" || fail 'the application is not signed ad hoc'
echo 'the .dmg holds what it should, and its application verifies'

#!/usr/bin/env bash
# The Linux packages on a machine with nothing of ours installed (#793): CI's
# Desktop package (Linux) job. It installs the .deb with apt and so writes to
# /usr, so it is not for a developer's own machine.
#
#   linux-package-cycle.sh deb <package.deb>
#   linux-package-cycle.sh appimage <package.AppImage>
#   linux-package-cycle.sh connect <connect.deb> <package.deb>
#
# deb: installed with apt; af-mcp, the bundle, the plugin, the notices, the
# desktop entry and the MIME type looked for where the application and the
# system look; af-mcp asked to initialize, and the plugin's copy too; the
# application started headless (xvfb), saying what it read and where it
# finds af-mcp, the bundle and the plugin; a `.sacm` file opened by the
# system's association; then purged, and each of those looked for again.
#
# appimage: unpacked and looked through the same way, then started through
# its runtime, which mounts it, where the application must say that its
# place does not last (DI10).
#
# connect: Assurance Forge Connect's .deb (#1621) installed with apt and
# looked through, af-mcp asked to initialize, and the program started
# headless; then the application's .deb installed over it, which takes its
# place, as both put af-mcp in /usr/bin; then purged.

set -euo pipefail
if [ -z "${GITHUB_ACTIONS:-}" ]; then
  echo 'this runs on a CI runner only: it installs the application with apt' >&2
  exit 1
fi

workspace=${GITHUB_WORKSPACE:?}
scratch="${RUNNER_TEMP:?}/af-linux-package"
sample="$workspace/testdata/sacm/sacm_example_core_argument.sacm.xmi"
product='Assurance Forge'
package=assurance-forge
mime=application/vnd.assurance-forge.sacm+xml
init='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"ci","version":"0"}}}'

fail() {
  echo "::error title=Linux package::$*" >&2
  exit 1
}

# The files a package holds under the root $1, where the application looks
# for them: af-mcp beside the executable, `agents/` and the notices in the
# resource folder (`usr/lib/<product>`, Tauri's on Linux).
check_layout() {
  # Local, as bash's locals are seen by the functions called: the caller's
  # own names are left alone.
  local root=$1 resources="$1/usr/lib/$product" program file
  for program in "$root/usr/bin/af-desktop" "$root/usr/bin/af-mcp" \
    "$resources/agents/claude-code/plugins/assurance-forge/server/af-mcp"; do
    [ -f "$program" ] || fail "$program is not there"
    [ -x "$program" ] || fail "$program is not executable"
  done
  for file in "$resources/agents/claude-code/.claude-plugin/marketplace.json" \
    "$resources/LICENSE.md" "$resources/THIRD-PARTY-NOTICES.md"; do
    [ -f "$file" ] || fail "$file is not there"
  done
  compgen -G "$resources/agents/*.mcpb" > /dev/null || fail "no bundle in $resources/agents"
  echo "-- the layout under $root"
  ls -l "$root"/usr/bin/af-* "$resources" "$resources/agents"
}

# The desktop entry $1 passes the file on and names the MIME type.
check_entry() {
  [ -f "$1" ] || fail "$1 is not there"
  echo "-- $1"
  cat "$1"
  desktop-file-validate "$1" || fail "$1 is not a valid desktop entry"
  grep -qxF 'Exec=af-desktop %f' "$1" || fail "$1 does not pass the file on"
  grep -qxF "MimeType=$mime;" "$1" || fail "$1 does not name $mime"
}

# af-mcp at $1 answers initialize.
answers() {
  local answer
  answer=$(printf '%s\n' "$init" | timeout 30 "$1" --allow "$workspace/testdata/sacm") ||
    fail "$1 did not answer initialize"
  echo "$answer" | head -c 300
  echo
  grep -qF '"serverInfo":{"name":"af-mcp"' <<< "$answer" || fail "$1 did not answer initialize"
}

# The application $1 started headless with the sample (--smoke): it opens
# it, has a window, and says where it finds af-mcp; that line must be $2,
# or, when $3 is `mount`, start with it and name af-mcp in an AppImage's
# mount: `<folder>/.mount_<new each time>/usr/bin/af-mcp`, where the folder
# is the runtime's ($TMPDIR, or /tmp).
smoke() {
  local program=$1 agents=$2 match=${3:-whole} log="$scratch/smoke.log" code=0 line found=""
  # Both streams: some xvfb-run send the command's stderr to stdout.
  xvfb-run -a "$program" --smoke "$sample" > "$log" 2>&1 || code=$?
  echo "-- $program --smoke"
  cat "$log"
  [ "$code" -eq 0 ] || fail "$program --smoke exited with $code"
  grep -qE '^af-desktop opened .* revision=1 nodes=8 edges=7 ' "$log" || fail "$program did not open the sample"
  grep -qxF 'af-desktop smoke window=true' "$log" || fail "$program had no window"
  while IFS= read -r line; do
    if [ "$line" = "$agents" ] || { [ "$match" = mount ] && [[ $line == "$agents"/*/.mount_*/usr/bin/af-mcp ]]; }; then found=1; fi
  done < "$log"
  [ -n "$found" ] || fail "$program does not find what it should: not '$agents'"
}

# Nothing of ours is installed, so what is found was put there by the package.
nothing_installed() {
  local when=$1 path
  if dpkg -s "$package" > /dev/null 2>&1; then fail "$when: $package is installed"; fi
  for path in /usr/bin/af-desktop /usr/bin/af-mcp "/usr/lib/$product" \
    "/usr/share/applications/$product.desktop" "/usr/share/mime/packages/$package.xml"; do
    if [ -e "$path" ]; then fail "$when: $path is there"; fi
  done
  if grep -qsF "$mime" /usr/share/mime/globs2; then fail "$when: the MIME database knows $mime"; fi
}

deb() {
  local deb=$scratch/$package.deb
  # The bundler's name has a space in it, which apt reads as two.
  cp "$1" "$deb"
  echo "-- $(basename "$1"): $(stat -c %s "$1") bytes"
  dpkg-deb --info "$deb"
  dpkg-deb --contents "$deb"
  nothing_installed 'before'

  sudo apt-get install -y --no-install-recommends "$deb"
  check_layout ''
  check_entry "/usr/share/applications/$product.desktop"
  [ -f "/usr/share/mime/packages/$package.xml" ] || fail "the MIME type is not installed"
  # dpkg's triggers have run: the MIME database and the desktop entries' cache.
  grep -F "$mime" /usr/share/mime/globs2 || fail "the MIME database does not know *.sacm"
  answers /usr/bin/af-mcp
  answers "/usr/lib/$product/agents/claude-code/plugins/assurance-forge/server/af-mcp"
  smoke /usr/bin/af-desktop 'af-desktop smoke agents found=true bundle=true plugin=true temporary=none path=/usr/bin/af-mcp'

  # A case's file, as the system sees it and opens it.
  local sacm=$scratch/case.sacm log=$scratch/opened.log
  cp "$sample" "$sacm"
  gio info -a standard::content-type "$sacm" | tee "$scratch/type.txt"
  grep -qF "standard::content-type: $mime" "$scratch/type.txt" || fail "the system does not see a .sacm file as $mime"
  gio mime "$mime" | tee "$scratch/handlers.txt"
  grep -qF "$product.desktop" "$scratch/handlers.txt" || fail "the system offers no $product for $mime"
  # Opened as a file manager opens it: the application starts with the file
  # (Exec's %f) and says what it read; it is then ended, as no --smoke was given.
  xvfb-run -a bash -c '
    gio open "$1" > "$2" 2>&1 || exit 1
    for _ in $(seq 60); do
      grep -q "^af-desktop opened " "$2" && break
      sleep 1
    done
    pgrep -a af-desktop || true
    pkill -x af-desktop || true
    sleep 2
  ' _ "$sacm" "$log" || fail "gio open failed"
  echo "-- $sacm opened by the system"
  cat "$log"
  grep -qE "^af-desktop opened .*/case\.sacm revision=1 nodes=8 edges=7 " "$log" ||
    fail "the system's association did not open $sacm in the application"

  sudo apt-get purge -y "$package"
  nothing_installed 'after the purge'
  gio info -a standard::content-type "$sacm"
  echo "the .deb installs, runs, opens a .sacm file and purges as it should"
}

appimage() {
  local file
  file=$(realpath "$1")
  chmod +x "$file"
  echo "-- $(basename "$file"): $(stat -c %s "$file") bytes"
  (cd "$scratch" && "$file" --appimage-extract > /dev/null)
  local root=$scratch/squashfs-root
  check_layout "$root"
  check_entry "$root/$product.desktop"
  answers "$root/usr/bin/af-mcp"
  # Through the runtime, as a user starts it: mounted in .mount_* under its
  # temporary folder, a place that does not last.
  smoke "$file" 'af-desktop smoke agents found=true bundle=true plugin=true temporary=appImage path=' mount
  echo "the AppImage holds what it should and runs from its mount"
}

connect() {
  local connect=$scratch/connect.deb deb=$scratch/$package.deb name=assurance-forge-connect
  local resources='/usr/lib/Assurance Forge Connect' log=$scratch/connect.log file
  cp "$1" "$connect"
  cp "$2" "$deb"
  echo "-- $(basename "$1"): $(stat -c %s "$1") bytes"
  dpkg-deb --info "$connect"
  dpkg-deb --contents "$connect"
  nothing_installed 'before'

  sudo apt-get install -y --no-install-recommends "$connect"
  for file in /usr/bin/af-connect-app /usr/bin/af-mcp; do
    [ -x "$file" ] || fail "$file is not there or not executable"
  done
  for file in LICENSE.md THIRD-PARTY-NOTICES.md THIRD-PARTY-LICENCES.txt; do
    [ -f "$resources/$file" ] || fail "$resources/$file is not there"
  done
  answers /usr/bin/af-mcp
  xvfb-run -a /usr/bin/af-connect-app --smoke > "$log" 2>&1 || { cat "$log"; fail 'af-connect-app --smoke failed'; }
  cat "$log"
  grep -qxF 'af-connect-app smoke window=true' "$log" || fail 'af-connect-app had no window'
  grep -qF ' temporary=none path=/usr/bin/af-mcp' "$log" || fail 'af-connect-app does not find its af-mcp'

  sudo apt-get install -y --no-install-recommends "$deb"
  if [ -e /usr/bin/af-connect-app ]; then fail 'the application did not take the place of Connect'; fi
  answers /usr/bin/af-mcp
  sudo apt-get purge -y "$package" "$name"
  nothing_installed 'after the purge'
  echo 'the .deb of Connect installs, runs, and gives way to the application'
}

rm -rf "$scratch"
mkdir -p "$scratch"
case "${1:-}" in
  deb) deb "${2:?a .deb}" ;;
  appimage) appimage "${2:?an AppImage}" ;;
  connect) connect "${2:?a .deb of Connect}" "${3:?the .deb of the application}" ;;
  *) fail "usage: $0 deb <package.deb> | appimage <package.AppImage> | connect <connect.deb> <package.deb>" ;;
esac

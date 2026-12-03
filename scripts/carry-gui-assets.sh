#!/usr/bin/env bash
# Every public release must offer the GUI (a paid product), and the GUI updater reads
# releases/latest/download/latest.json. GUI installers are published by the private GUI
# pipeline onto the tag of the same version, so an MCP-only release has none. This copies
# the newest older GUI assets onto it. latest.json keeps pointing at its original tag.
# If the GUI pipeline later publishes this version, it replaces the carried files.
#
# Usage: carry-gui-assets.sh <tag> <owner/repo>      DRY_RUN=1: download and verify only
# Requires: gh (GH_TOKEN with contents:write unless DRY_RUN), jq, sha256sum or shasum.
set -euo pipefail

TAG="${1:?usage: carry-gui-assets.sh <tag> <owner/repo>}"
REPO="${2:?usage: carry-gui-assets.sh <tag> <owner/repo>}"
[[ "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Tag must look like v1.2.3: $TAG" >&2; exit 1; }

asset_names() { gh release view "$1" --repo "$REPO" --json assets --jq '.assets[].name'; }

# latest.json is uploaded last, so its presence means the GUI set is complete.
if asset_names "$TAG" | grep -qx 'latest.json'; then
  echo "$TAG already has GUI assets; nothing to carry."
  exit 0
fi

# Newest published release older than TAG that carries latest.json.
SOURCE="$(gh api "repos/$REPO/releases?per_page=100" | jq -r --arg tag "$TAG" '
  def ver: ltrimstr("v") | split(".") | map(tonumber);
  [ .[]
    | select(.draft == false and .prerelease == false)
    | select(.tag_name | test("^v[0-9]+\\.[0-9]+\\.[0-9]+$"))
    | select((.tag_name | ver) < ($tag | ver))
    | select(any(.assets[]; .name == "latest.json")) ]
  | sort_by(.tag_name | ver) | last | .tag_name // empty')"
[[ -n "$SOURCE" ]] || { echo "No older release with GUI assets found; $TAG would ship without the GUI." >&2; exit 1; }
echo "Carrying GUI assets from $SOURCE to $TAG"

DIR="$(mktemp -d)"
trap 'rm -rf "$DIR"' EXIT
# release.rms-memory-gui.json is left behind on purpose: the update server must not
# read it as a release of this tag.
gh release download "$SOURCE" --repo "$REPO" --dir "$DIR" --pattern 'rms_memory_gui*' --pattern 'latest.json'

(
  cd "$DIR"
  if command -v sha256sum >/dev/null; then sha256sum -c rms_memory_gui_SHA256SUMS.txt
  else shasum -a 256 -c rms_memory_gui_SHA256SUMS.txt; fi
  for pattern in '*.dmg' '*.msi' '*.exe' '*.AppImage' '*.deb' '*.rpm' latest.json; do
    compgen -G "$pattern" >/dev/null || { echo "Missing $pattern in $SOURCE" >&2; exit 1; }
  done
)

if [[ "${DRY_RUN:-}" == 1 ]]; then
  echo "Dry run: would upload $(ls "$DIR" | wc -l | tr -d ' ') files to $TAG"
  exit 0
fi

find "$DIR" -type f ! -name latest.json -print0 | xargs -0 gh release upload "$TAG" --repo "$REPO" --clobber
gh release upload "$TAG" "$DIR/latest.json" --repo "$REPO" --clobber
asset_names "$TAG" | grep -qx 'latest.json'
echo "GUI assets from $SOURCE are attached to $TAG"

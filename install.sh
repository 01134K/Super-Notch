#!/usr/bin/env bash
# Installs or updates Super-Notch from the latest GitHub release:
#
#   curl -fsSL https://raw.githubusercontent.com/01134K/Super-Notch/main/install.sh | bash
#
# Remove it again (settings are kept unless you add --purge):
#
#   curl -fsSL https://raw.githubusercontent.com/01134K/Super-Notch/main/install.sh | bash -s -- --uninstall
#
# curl does not mark what it downloads as quarantined, so macOS opens the
# app without the "could not verify" prompts a browser download gets.
set -euo pipefail

REPO="${SUPER_NOTCH_REPO:-01134K/Super-Notch}"
APP="/Applications/Super-Notch.app"
ID="com.supernotch.desktop"

say() { printf '\033[1m%s\033[0m\n' "$*"; }
fail() { printf '\033[31m❌ %s\033[0m\n' "$*" >&2; exit 1; }

quit_app() {
  if pgrep -xq super-notch; then
    osascript -e 'quit app "Super-Notch"' >/dev/null 2>&1 || true
    for _ in 1 2 3 4 5 6 7 8 9 10; do pgrep -xq super-notch || return 0; sleep 0.5; done
    pkill -x super-notch || true
  fi
}

uninstall() {
  quit_app
  rm -rf "$APP"
  launchctl bootout "gui/$(id -u)/$ID" >/dev/null 2>&1 || true
  rm -f "$HOME/Library/LaunchAgents/$ID.plist"
  if [ "${1:-}" = "--purge" ]; then
    rm -rf "$HOME/Library/Application Support/$ID" "$HOME/Library/Caches/$ID"
    say "🗑  Super-Notch and its settings are removed."
  else
    say "🗑  Super-Notch is removed (settings kept in ~/Library/Application Support/$ID)."
  fi
}

case "${1:-}" in
  --uninstall) uninstall "${2:-}"; exit 0 ;;
  "") ;;
  *) fail "unknown option $1 (use --uninstall [--purge])" ;;
esac

[ "$(uname -s)" = "Darwin" ] || fail "Super-Notch runs on macOS only."
MAJOR="$(sw_vers -productVersion | cut -d. -f1)"
[ "$MAJOR" -ge 13 ] || fail "Super-Notch needs macOS 13 or later."

say "🔎 Looking for the latest release of ${REPO}…"
DMG_URL=""
if RELEASE="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" 2>/dev/null)"; then
  json() { printf '%s' "$RELEASE" | plutil -extract "$1" raw -o - - 2>/dev/null; }
  TAG="$(json tag_name)" || TAG=""
  COUNT="$(json assets)" || COUNT=0
  for ((i = 0; i < COUNT; i++)); do
    URL="$(json "assets.$i.browser_download_url")" || continue
    case "$URL" in *.dmg) DMG_URL="$URL"; break ;; esac
  done
else
  # The API allows 60 requests an hour per address; the release page has no
  # such limit. Its /latest redirects to the newest tag, and the release
  # workflow names the file after the version.
  LATEST="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest")" || LATEST=""
  TAG="${LATEST##*/tag/}"
  case "$LATEST" in
    */tag/v*) DMG_URL="https://github.com/$REPO/releases/download/$TAG/Super-Notch_${TAG#v}_universal.dmg" ;;
    *) fail "no release found for $REPO (or GitHub is unreachable)." ;;
  esac
fi
[ -n "$DMG_URL" ] || fail "the latest release has no .dmg."

TMP="$(mktemp -d)"
MOUNT="$TMP/mount"
cleanup() { hdiutil detach "$MOUNT" -quiet >/dev/null 2>&1 || true; rm -rf "$TMP"; }
trap cleanup EXIT

say "⬇️  Downloading Super-Notch ${TAG}…"
curl -fL --progress-bar -o "$TMP/Super-Notch.dmg" "$DMG_URL" || fail "download failed."

hdiutil attach "$TMP/Super-Notch.dmg" -nobrowse -readonly -mountpoint "$MOUNT" -quiet || fail "could not open the .dmg."
[ -d "$MOUNT/Super-Notch.app" ] || fail "the .dmg has no Super-Notch.app."

quit_app
say "📦 Installing to /Applications…"
rm -rf "$APP"
ditto "$MOUNT/Super-Notch.app" "$APP" || fail "could not copy to /Applications (try again with sudo)."
xattr -dr com.apple.quarantine "$APP" 2>/dev/null || true

open "$APP"
say "✅ Super-Notch ${TAG} is installed. Point at the notch to open it."

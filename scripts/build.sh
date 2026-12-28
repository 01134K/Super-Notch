#!/usr/bin/env bash
# Builds Super-Notch. Usage: scripts/build.sh [app|dmg]   (default: app)
# Signs with the "Super-Notch Dev" certificate when it exists
# (see scripts/setup-signing.sh), otherwise falls back to ad-hoc signing.
set -euo pipefail
cd "$(dirname "$0")/.."
[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"

IDENTITY="Super-Notch Dev"
if security find-identity -v -p codesigning | grep -q "\"$IDENTITY\""; then
  export APPLE_SIGNING_IDENTITY="$IDENTITY"
  echo "🔏 Signing with \"$IDENTITY\""
else
  echo "⚠️  \"$IDENTITY\" not found — ad-hoc signing (run scripts/setup-signing.sh to keep permissions across builds)"
fi

case "${1:-app}" in
  dmg) BUNDLES="app,dmg" ;;  # keep the .app too
  *)   BUNDLES="${1:-app}" ;;
esac
cargo tauri build --bundles "$BUNDLES"

echo
echo "📦 Output: target/release/bundle/"
ls -d target/release/bundle/*/* 2>/dev/null || true

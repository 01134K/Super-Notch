#!/usr/bin/env bash
# Turns the identity kept by scripts/setup-signing.sh into the two GitHub
# Actions secrets the release workflow signs with.
# Usage: scripts/export-signing.sh
#
# Keep the files and their password private: anyone with them can sign apps
# that macOS treats as Super-Notch. Never commit them.
set -euo pipefail

KEEP="$HOME/Super-Notch-signing"
if [ ! -f "$KEEP/Super-Notch-Dev.p12" ] || [ ! -f "$KEEP/password.txt" ]; then
  echo "❌ No saved identity in $KEEP. Run scripts/setup-signing.sh first" >&2
  echo "   (a certificate made before it kept a copy can be exported from Keychain Access)." >&2
  exit 1
fi

base64 -i "$KEEP/Super-Notch-Dev.p12" > "$KEEP/APPLE_CERTIFICATE.txt"
cp "$KEEP/password.txt" "$KEEP/APPLE_CERTIFICATE_PASSWORD.txt"
chmod 600 "$KEEP"/*

echo "✅ Exported to $KEEP"
echo "   Add two repository secrets on GitHub (Settings → Secrets and variables → Actions):"
echo "   APPLE_CERTIFICATE           = contents of APPLE_CERTIFICATE.txt"
echo "   APPLE_CERTIFICATE_PASSWORD  = contents of APPLE_CERTIFICATE_PASSWORD.txt"

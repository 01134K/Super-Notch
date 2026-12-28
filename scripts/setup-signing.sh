#!/usr/bin/env bash
# Creates a free self-signed code-signing certificate in the login keychain.
# Signing every build with the same certificate keeps macOS' Accessibility
# permission from resetting after each rebuild/update. Run once per Mac.
#
# A copy of the identity is kept in ~/Super-Notch-signing so that
# scripts/export-signing.sh can hand it to GitHub Actions later, even when the
# keychain holds other identities (e.g. Super-Touchpad's).
set -euo pipefail

NAME="Super-Notch Dev"
KEYCHAIN="$HOME/Library/Keychains/login.keychain-db"
KEEP="$HOME/Super-Notch-signing"

if security find-identity -v -p codesigning | grep -q "\"$NAME\""; then
  echo "✅ Certificate \"$NAME\" already exists."
  exit 0
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/cert.cnf" <<CNF
[req]
distinguished_name = dn
x509_extensions = ext
prompt = no
[dn]
CN = $NAME
[ext]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
CNF

PASSWORD="$(/usr/bin/openssl rand -hex 24)"
# /usr/bin/openssl (LibreSSL) writes a .p12 that `security import` accepts.
/usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 3650 \
  -config "$TMP/cert.cnf" -keyout "$TMP/key.pem" -out "$TMP/cert.pem" 2>/dev/null
/usr/bin/openssl pkcs12 -export -name "$NAME" -passout "pass:$PASSWORD" \
  -inkey "$TMP/key.pem" -in "$TMP/cert.pem" -out "$TMP/identity.p12"

security import "$TMP/identity.p12" -k "$KEYCHAIN" -P "$PASSWORD" -T /usr/bin/codesign

mkdir -p "$KEEP"
chmod 700 "$KEEP"
cp "$TMP/identity.p12" "$KEEP/Super-Notch-Dev.p12"
printf '%s' "$PASSWORD" > "$KEEP/password.txt"
chmod 600 "$KEEP"/*

echo "🔐 macOS will now ask for your password to trust the certificate for code signing…"
security add-trusted-cert -r trustRoot -p codeSign -k "$KEYCHAIN" "$TMP/cert.pem"

security find-identity -v -p codesigning | grep "\"$NAME\"" && echo "✅ Done. A copy of the identity is in $KEEP (keep it private)."

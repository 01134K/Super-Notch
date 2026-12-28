#!/usr/bin/env bash
# Bumps the version, commits, tags and pushes; GitHub Actions then builds
# the .dmg and publishes the release. Usage: scripts/release.sh 1.0.0
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="${1:?usage: scripts/release.sh <version>, e.g. 1.0.0}"
VERSION="${VERSION#v}"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "❌ version must look like 1.2.3" >&2; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "❌ commit or stash your changes first" >&2; exit 1; }
git rev-parse "v$VERSION" >/dev/null 2>&1 && { echo "❌ tag v$VERSION already exists" >&2; exit 1; }

# The workspace version is the only `version = ` line in [workspace.package].
sed -i '' -E "/^\[workspace\.package\]/,/^\[/ s/^version = \".*\"/version = \"$VERSION\"/" Cargo.toml
sed -i '' -E "s/^  \"version\": \".*\",/  \"version\": \"$VERSION\",/" src-tauri/tauri.conf.json
[ -f "$HOME/.cargo/env" ] && source "$HOME/.cargo/env"
cargo update --workspace -q

git add Cargo.toml Cargo.lock src-tauri/tauri.conf.json
git commit -q -m "Release v$VERSION"
git tag "v$VERSION"
git push -q origin HEAD "v$VERSION"
echo "🚀 Pushed v$VERSION — follow the build in the repository's Actions tab."

#!/usr/bin/env bash
set -euo pipefail

# Bump Daleph workspace version across Cargo.toml, Cargo.lock, and all PKGBUILDs.
# Usage: ./scripts/release.sh X.Y.Z

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 X.Y.Z" >&2
  exit 1
fi

VER="${1#v}"
if [[ ! "$VER" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Error: version must match X.Y.Z (got: $1)" >&2
  exit 1
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

python3 - "$VER" <<'PY'
import pathlib, re, sys
ver = sys.argv[1]
p = pathlib.Path("Cargo.toml")
text = p.read_text()
updated, count = re.subn(
    r'(\[workspace\.package\][^\[]*?^version\s*=\s*")[^"]+(")',
    rf'\g<1>{ver}\2',
    text,
    count=1,
    flags=re.M | re.S,
)
assert count == 1, "Failed to update [workspace.package] version in Cargo.toml"
p.write_text(updated)
PY

for pkg in packaging/*/PKGBUILD packaging/aur/*/PKGBUILD; do
  sed -i "s/^pkgver=.*/pkgver=${VER}/" "$pkg"
  sed -i "s/^pkgrel=.*/pkgrel=1/" "$pkg"
  (cd "$(dirname "$pkg")" && makepkg --printsrcinfo >/dev/null)
done

cargo check --workspace --offline >/dev/null

echo "Updated workspace and PKGBUILDs to v${VER}."
echo
echo "Next steps:"
echo "  1. Update CHANGELOG.md with a '## v${VER}' section above '___'"
echo "  2. Run checks and commit:"
echo "       cargo test --workspace --locked"
echo "       git add Cargo.toml Cargo.lock CHANGELOG.md packaging/"
echo "       git commit -m \"chore(release): prepare v${VER}\""
echo "  3. Tag and push to trigger .github/workflows/release.yml + aur.yml:"
echo "       git tag -a \"v${VER}\" -m \"Release v${VER}\""
echo "       git push origin main \"v${VER}\""

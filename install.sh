#!/bin/sh
# Install or update the Hatboo CLI from GitHub Releases.
#
#   GITHUB_TOKEN=... sh install.sh
#
# The repository is private, so a token with repo read access is required.
# Optional environment:
#   HATBOO_VERSION      tag to install (default: the latest release)
#   HATBOO_INSTALL_DIR  install directory (default: ~/.local/bin, or
#                       /usr/local/bin when HOME is not writable)
#   GITHUB_TOKEN        or GH_TOKEN
set -eu

REPO="egosocratico-star/Hatboo"
TOKEN="${GITHUB_TOKEN:-${GH_TOKEN:-}}"

if [ -z "$TOKEN" ]; then
  echo "error: set GITHUB_TOKEN (or GH_TOKEN); the release repository is private" >&2
  exit 1
fi

os="$(uname -s)"
arch="$(uname -m)"
case "$os:$arch" in
  Linux:x86_64)  asset="hatboo-x86_64-unknown-linux-gnu.zip" ;;
  Linux:aarch64|Linux:arm64) asset="hatboo-aarch64-unknown-linux-gnu.zip" ;;
  Darwin:x86_64) asset="hatboo-x86_64-apple-darwin.zip" ;;
  Darwin:arm64)  asset="hatboo-aarch64-apple-darwin.zip" ;;
  *)
    echo "error: unsupported platform $os/$arch" >&2
    exit 1
    ;;
esac

api="https://api.github.com/repos/$REPO/releases"
if [ -n "${HATBOO_VERSION:-}" ]; then
  release_url="$api/tags/$HATBOO_VERSION"
else
  release_url="$api/latest"
fi

auth="Authorization: Bearer $TOKEN"
accept="Accept: application/vnd.github+json"

json="$(curl -fsSL -H "$auth" -H "$accept" "$release_url")" || {
  echo "error: could not read release metadata" >&2
  exit 1
}

# Match the exact asset and its checksum sidecar.
asset_url="$(printf '%s' "$json" | tr ',' '\n' | grep -o "https://[^\"]*/$asset" | head -n 1)"
sum_url="$(printf '%s' "$json" | tr ',' '\n' | grep -o "https://[^\"]*/$asset.sha256" | head -n 1)"

if [ -z "$asset_url" ]; then
  echo "error: release does not contain $asset" >&2
  exit 1
fi

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

echo "Downloading $asset..."
curl -fsSL -H "$auth" -H "Accept: application/octet-stream" -o "$tmpdir/$asset" "$asset_url"

if [ -n "$sum_url" ]; then
  curl -fsSL -H "$auth" -H "Accept: application/octet-stream" -o "$tmpdir/$asset.sha256" "$sum_url"
  expected="$(cut -d' ' -f1 "$tmpdir/$asset.sha256")"
  if command -v sha256sum >/dev/null 2>&1; then
    actual="$(sha256sum "$tmpdir/$asset" | cut -d' ' -f1)"
  else
    actual="$(shasum -a 256 "$tmpdir/$asset" | cut -d' ' -f1)"
  fi
  if [ "$expected" != "$actual" ]; then
    echo "error: SHA-256 mismatch (expected $expected, got $actual)" >&2
    exit 1
  fi
  echo "Checksum verified."
else
  echo "warning: no checksum published for $asset" >&2
fi

if command -v unzip >/dev/null 2>&1; then
  unzip -q "$tmpdir/$asset" -d "$tmpdir"
else
  python3 -m zipfile -e "$tmpdir/$asset" "$tmpdir"
fi

install_dir="${HATBOO_INSTALL_DIR:-}"
if [ -z "$install_dir" ]; then
  if [ -w "${HOME:-/nonexistent}" ]; then
    install_dir="$HOME/.local/bin"
  else
    install_dir="/usr/local/bin"
  fi
fi
mkdir -p "$install_dir"
install -m 755 "$tmpdir/hatboo" "$install_dir/hatboo"

echo "Installed hatboo to $install_dir/hatboo"
case ":$PATH:" in
  *":$install_dir:"*) ;;
  *) echo "Add $install_dir to PATH to run it." ;;
esac

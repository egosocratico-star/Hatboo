#!/bin/sh
# Install or update the Hatboo CLI from GitHub Releases.
#
#   sh install.sh
#
# Optional environment:
#   HATBOO_VERSION      tag to install (default: the latest release)
#   HATBOO_INSTALL_DIR  install directory (default: ~/.local/bin, or
#                       /usr/local/bin when HOME is not writable)
#   GITHUB_TOKEN        or GH_TOKEN: optional, only raises the API rate limit
set -eu

REPO="egosocratico-star/Hatboo"
TOKEN="${GITHUB_TOKEN:-${GH_TOKEN:-}}"

# curl wrapper: authenticate only when a token was provided.
fetch() {
  if [ -n "$TOKEN" ]; then
    curl -fsSL -H "Authorization: Bearer $TOKEN" "$@"
  else
    curl -fsSL "$@"
  fi
}

os="$(uname -s)"
arch="$(uname -m)"
case "$os:$arch" in
  Linux:x86_64)  asset="hatboo-x86_64-unknown-linux-gnu.zip" ;;
  Linux:aarch64|Linux:arm64) asset="hatboo-aarch64-unknown-linux-gnu.zip" ;;
  Darwin:x86_64) asset="hatboo-x86_64-apple-darwin.zip" ;;
  Darwin:arm64)  asset="hatboo-aarch64-apple-darwin.zip" ;;
  # Git Bash, MSYS2 and Cygwin on Windows.
  MINGW*:x86_64|MSYS*:x86_64|CYGWIN*:x86_64) asset="hatboo-x86_64-pc-windows-msvc.zip" ;;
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

accept="Accept: application/vnd.github+json"

json="$(fetch -H "$accept" "$release_url")" || {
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
fetch -H "Accept: application/octet-stream" -o "$tmpdir/$asset" "$asset_url"

if [ -n "$sum_url" ]; then
  fetch -H "Accept: application/octet-stream" -o "$tmpdir/$asset.sha256" "$sum_url"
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
elif command -v python3 >/dev/null 2>&1; then
  python3 -m zipfile -e "$tmpdir/$asset" "$tmpdir"
elif command -v python >/dev/null 2>&1; then
  python -m zipfile -e "$tmpdir/$asset" "$tmpdir"
else
  echo "error: need unzip or python to extract the archive" >&2
  exit 1
fi

install_dir="${HATBOO_INSTALL_DIR:-}"
if [ -z "$install_dir" ]; then
  if [ -w "${HOME:-/nonexistent}" ]; then
    install_dir="$HOME/.local/bin"
  else
    install_dir="/usr/local/bin"
  fi
fi
binary="hatboo"
case "$os" in
  MINGW*|MSYS*|CYGWIN*) binary="hatboo.exe" ;;
esac
mkdir -p "$install_dir"
install -m 755 "$tmpdir/$binary" "$install_dir/$binary"

echo "Installed hatboo to $install_dir/$binary"
case ":$PATH:" in
  *":$install_dir:"*) ;;
  *)
    echo "Add $install_dir to PATH, for example:"
    echo "  export PATH=\"$install_dir:\$PATH\""
    ;;
esac

existing="$(command -v hatboo 2>/dev/null || true)"
if [ -n "$existing" ] && [ "$existing" != "$install_dir/$binary" ] && [ "$existing" != "$install_dir/hatboo" ]; then
  echo "warning: another 'hatboo' was found at $existing and may take precedence" >&2
fi

echo
echo "Next steps:"
echo "  hatboo configure    # choose a provider and model"
echo "  hatboo doctor       # check the setup"
echo "  hatboo session      # start working"

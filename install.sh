#!/bin/sh
#
# ccting installer.
#
# Downloads a prebuilt ccting binary from GitHub Releases and places it on your PATH.
# No Rust toolchain, no build tools and no clone are needed.
#
#   curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh | sh
#
# Then, optionally, wire the ccting skill into your AI coding harnesses:
#   ccting install
#
# Upgrade:   re-run the curl command.
# Uninstall: curl -fsSL https://raw.githubusercontent.com/codedaptive/ting/main/install.sh | sh -s -- --uninstall
#            (removes the binary and the link on your PATH; run `ccting uninstall`
#             first to remove the harness skill files it wired.)
#
# Environment:
#   CCTING_VERSION      release tag to install (default: latest), for example v1.2.0
#   CCTING_INSTALL_DIR  where the binary goes   (default: ~/.ccting/bin)
#   CCTING_BIN_DIR      where the link goes     (default: ~/.local/bin)
set -eu

REPO="${CCTING_REPO:-codedaptive/ting}"

# Pinned codesign designated requirement for macOS: an Apple-issued certificate whose team is Codedaptive's
# (G94X5T5GK7, the team in "Developer ID Application: Codedaptive, LLC (G94X5T5GK7)", the identity release.yml
# signs with). A validly signed binary from any other team is rejected.
# Gatekeeper alone accepts any notarized publisher; this pins the publisher.
MACOS_CODESIGN_REQUIREMENT="${CCTING_MACOS_CODESIGN_REQUIREMENT:-anchor apple generic and certificate leaf[subject.OU] = \"G94X5T5GK7\"}"
INSTALL_DIR="${CCTING_INSTALL_DIR:-$HOME/.ccting/bin}"
BIN_DIR="${CCTING_BIN_DIR:-$HOME/.local/bin}"

if [ "${1:-}" = "--uninstall" ]; then
  # Remove the link only when it points at the copy this script installed.
  if [ -L "$BIN_DIR/ccting" ] && [ "$(readlink "$BIN_DIR/ccting")" = "$INSTALL_DIR/ccting" ]; then
    rm -f "$BIN_DIR/ccting"
    echo "Removed $BIN_DIR/ccting"
  elif [ -e "$BIN_DIR/ccting" ]; then
    echo "Left $BIN_DIR/ccting in place: it is not the link this script made. \`ccting uninstall\` removes a copy it placed itself."
  fi
  rm -f "$INSTALL_DIR/ccting"
  echo "Removed $INSTALL_DIR/ccting"
  # Remove the folders only when they are empty; never touch anything else in them.
  rmdir "$INSTALL_DIR" 2>/dev/null || true
  if [ "$INSTALL_DIR" = "$HOME/.ccting/bin" ]; then
    rmdir "$HOME/.ccting" 2>/dev/null || true
  fi
  echo "Harness skill files are left intact; run \`ccting uninstall\` before this to remove them."
  exit 0
fi

# 1. Detect the platform: the target string the release assets use
#    (ccting-<version>-<os>-<arch>.tar.gz; see .github/workflows/release.yml).
os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
  Darwin) os="macos" ;;
  Linux)  os="linux" ;;
  *) echo "ccting: unsupported OS '$os'. On Windows, use install.ps1." >&2; exit 1 ;;
esac
case "$arch" in
  arm64|aarch64) arch="arm64" ;;
  x86_64|amd64)  arch="x86_64" ;;
  *) echo "ccting: unsupported architecture '$arch'." >&2; exit 1 ;;
esac
if [ "$os" = "macos" ] && [ "$arch" != "arm64" ]; then
  echo "ccting: Intel Macs are not supported; ccting for macOS runs on Apple Silicon (arm64) only." >&2
  exit 1
fi
target="${os}-${arch}"

# Calculate and verify release checksums before extracting downloaded archives.

sha256_file() {
  # SHA-256 hex digest of $1. Tries sha256sum (Linux), then shasum -a 256 (macOS). Fails closed:
  # aborts when neither exists, rather than proceeding with an unverified binary.
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    echo "ccting: sha256sum or shasum is required to verify release integrity." >&2
    exit 1
  fi
}

verify_checksum() {
  # Verify $1 (a downloaded file) against the SHA-256 recorded in $2 (checksums.txt) under the asset
  # name $3. Fails closed on a mismatch or when the asset is absent from checksums.txt.
  file="$1"
  checksums_file="$2"
  asset_name="$3"

  expected="$(awk -v name="$asset_name" '$2 == name { print $1; found=1; exit } END { if (!found) exit 1 }' "$checksums_file")" \
    || { echo "ccting: no checksum found for $asset_name in checksums.txt." >&2; exit 1; }
  actual="$(sha256_file "$file")"

  if [ "$actual" != "$expected" ]; then
    echo "ccting: checksum mismatch for $asset_name." >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    exit 1
  fi
}

MINISIGN_VERSION="0.12"
MINISIGN_MACOS_ASSET="minisign-${MINISIGN_VERSION}-macos.zip"
MINISIGN_MACOS_SHA256="89000b19535765f9cffc65a65d64a820f433ef6db8020667f7570e06bf6aac63"
MINISIGN_LINUX_ASSET="minisign-${MINISIGN_VERSION}-linux.tar.gz"
MINISIGN_LINUX_SHA256="9a599b48ba6eb7b1e80f12f36b94ceca7c00b7a5173c95c3efc88d9822957e73"

fetch_minisign() {
  ms_dir="$1"
  ms_base="https://github.com/jedisct1/minisign/releases/download/$MINISIGN_VERSION"
  case "$target" in
    macos-arm64)  ms_file="$MINISIGN_MACOS_ASSET"; ms_sha="$MINISIGN_MACOS_SHA256" ;;
    linux-x86_64) ms_file="$MINISIGN_LINUX_ASSET"; ms_sha="$MINISIGN_LINUX_SHA256"; ms_sub="x86_64" ;;
    linux-arm64)  ms_file="$MINISIGN_LINUX_ASSET"; ms_sha="$MINISIGN_LINUX_SHA256"; ms_sub="aarch64" ;;
    *) echo "ccting: minisign $MINISIGN_VERSION has no prebuilt copy for $target." >&2; return 1 ;;
  esac
  mkdir -p "$ms_dir/minisign-bin" || return 1
  curl -fsSL "$ms_base/$ms_file" -o "$ms_dir/$ms_file" \
    || { echo "ccting: could not fetch $ms_base/$ms_file." >&2; return 1; }
  ms_got="$(sha256_file "$ms_dir/$ms_file")"
  if [ "$ms_got" != "$ms_sha" ]; then
    echo "ccting: minisign download sha256 mismatch for $ms_file (expected $ms_sha, got $ms_got)." >&2
    return 1
  fi
  if [ "$os" = "macos" ]; then
    unzip -q -o "$ms_dir/$ms_file" minisign -d "$ms_dir/minisign-bin" || return 1
    ms_bin="$ms_dir/minisign-bin/minisign"
  else
    tar -xzf "$ms_dir/$ms_file" -C "$ms_dir/minisign-bin" || return 1
    ms_bin="$ms_dir/minisign-bin/minisign-linux/$ms_sub/minisign"
  fi
  [ -f "$ms_bin" ] || return 1
  chmod 0755 "$ms_bin" || return 1
  printf '%s\n' "$ms_bin"
}

verify_minisign() {
  checksums_file="$1"
  sig_file="$2"
  pub_key_file="$3"

  minisign_cmd="minisign"
  if ! command -v minisign >/dev/null 2>&1; then
    echo "minisign not found; fetching pinned minisign $MINISIGN_VERSION for this run..."
    minisign_cmd="$(fetch_minisign "$tmp")" || minisign_cmd=""
  fi
  if [ -z "$minisign_cmd" ]; then
    echo "ccting: minisign is required to check the release signature; it was not found and the pinned copy could not be fetched and verified." >&2
    echo "ccting: install minisign, then run this script again:" >&2
    echo "  Homebrew (macOS, Linux): brew install minisign" >&2
    echo "  Debian/Ubuntu:           apt-get install minisign" >&2
    echo "  Fedora:                  dnf install minisign" >&2
    echo "  Arch:                    pacman -S minisign" >&2
    echo "  From source:             https://github.com/jedisct1/minisign" >&2
    exit 1
  fi

  "$minisign_cmd" -V -p "$pub_key_file" -m "$checksums_file" -x "$sig_file" \
    || { echo "ccting: minisign signature verification FAILED for checksums.txt." >&2; \
         echo "ccting: the release may have been tampered with; do not proceed." >&2; exit 1; }
}

# 2. Resolve the version. Use the releases/latest web redirect (no API rate limit) and fall back to the
#    API. A pre-release is never "latest".
version="${CCTING_VERSION:-}"
if [ -z "$version" ]; then
  version="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" \
    | sed -n 's#.*/releases/tag/##p' | tr -d '\r')"
fi
if [ -z "$version" ]; then
  version="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
fi
[ -n "$version" ] || { echo "ccting: could not resolve the latest version; set CCTING_VERSION (for example CCTING_VERSION=v1.2.0)." >&2; exit 1; }
# Release tags are v-prefixed: accept a bare 1.2.0 too.
case "$version" in
  v*) ;;
  *) version="v$version" ;;
esac
# The version goes into download URLs and file names: hold it to the release-tag shape.
if ! printf '%s' "$version" | grep -Eq '^v[0-9]+(\.[0-9]+){2}(-[0-9A-Za-z.-]+)?$'; then
  echo "ccting: '$version' is not a release version (expected vMAJOR.MINOR.PATCH, for example v1.2.0)." >&2
  exit 1
fi

# 3. Download the archive, checksums.txt and the detached minisign signature. Verification order, each
#    step failing closed before the next:
#      1. minisign Ed25519 signature of checksums.txt, against the key embedded below.
#      2. SHA-256 of the archive against the now-authenticated checksums.txt.
#      3. Extraction, then (macOS) the code signature.
asset="ccting-${version}-${target}.tar.gz"
url="https://github.com/$REPO/releases/download/$version/$asset"
checksums_url="https://github.com/$REPO/releases/download/$version/checksums.txt"
checksums_sig_url="https://github.com/$REPO/releases/download/$version/checksums.txt.minisig"
echo "Installing ccting $version ($target)..."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$url" -o "$tmp/ccting.tar.gz" || { echo "ccting: download failed: $url" >&2; exit 1; }
curl -fsSL "$checksums_url" -o "$tmp/checksums.txt" || { echo "ccting: download failed: $checksums_url" >&2; exit 1; }
curl -fsSL "$checksums_sig_url" -o "$tmp/checksums.txt.minisig" \
  || { echo "ccting: download failed: $checksums_sig_url" >&2; exit 1; }

# The public key is embedded here rather than fetched or read from a repository path: under `curl | sh`
# there is no checkout, and a key fetched over the network could be substituted by whoever controls the
# download.
#
# Key ID: BC4D1E6ABCB5B788 (the same key as distribution/minisign.pub in this repository)
_pub_key="$tmp/minisign.pub"
printf 'untrusted comment: minisign public key BC4D1E6ABCB5B788\nRWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12\n' \
  > "$_pub_key"
verify_minisign "$tmp/checksums.txt" "$tmp/checksums.txt.minisig" "$_pub_key"
verify_checksum "$tmp/ccting.tar.gz" "$tmp/checksums.txt" "$asset"

# validate_archive_members preflights every member path in a tar archive before extraction. It rejects a
# member whose path is absolute or contains a parent-directory component (..), the two path-traversal
# forms that would let a bad archive write outside the extraction folder.
validate_archive_members() {
  archive="$1"
  bad_member=""
  # Read the member list from a file, not a pipe: a `tar | while` loop runs in a subshell and would lose
  # `bad_member`, and process substitution is not POSIX sh.
  members_list="$(mktemp)"
  tar -tzf "${archive}" > "${members_list}"
  while IFS= read -r member; do
    case "${member}" in
      /*) bad_member="${member}"; break ;;
    esac
    save_IFS="$IFS"
    IFS='/'
    # shellcheck disable=SC2086
    set -- ${member}
    IFS="$save_IFS"
    for component; do
      if [ "${component}" = ".." ]; then
        bad_member="${member}"; break 2
      fi
    done
  done < "${members_list}"
  rm -f "${members_list}"
  if [ -n "${bad_member}" ]; then
    echo "ccting: archive rejected: unsafe member path '${bad_member}'." >&2
    echo "ccting: the member has an absolute path or a '..' component." >&2
    exit 1
  fi
}

validate_archive_members "$tmp/ccting.tar.gz"
tar -xzf "$tmp/ccting.tar.gz" -C "$tmp"
[ -f "$tmp/ccting" ] || { echo "ccting: archive did not contain the expected binary." >&2; exit 1; }

verify_macos_binary() {
  binary="$1"
  codesign --verify --deep --strict --requirement "$MACOS_CODESIGN_REQUIREMENT" "$binary" \
    || { echo "ccting: codesign verification failed for the binary or its signer identity." >&2; exit 1; }
  spctl --assess --type open --context context:primary-signature "$binary" \
    || { echo "ccting: Gatekeeper assessment failed for the binary." >&2; exit 1; }
}

if [ "$os" = "macos" ]; then
  verify_macos_binary "$tmp/ccting"
fi

# 4. Place the binary and link it into the bin folder.
mkdir -p "$INSTALL_DIR"
install -m 0755 "$tmp/ccting" "$INSTALL_DIR/ccting"
mkdir -p "$BIN_DIR"
rm -f "$BIN_DIR/ccting"
ln -s "$INSTALL_DIR/ccting" "$BIN_DIR/ccting"
echo "Installed  $INSTALL_DIR/ccting"
echo "Linked     $BIN_DIR/ccting"

# macOS Gatekeeper quarantine: curl and tar do not set com.apple.quarantine, so Gatekeeper would never see
# the binary as downloaded from the internet. Setting the attribute makes it assess the binary on first run
# and catch a substituted or revoked one. The timestamp is hex seconds since the Unix epoch.
if [ "$os" = "macos" ]; then
  _qts="$(printf '%x' "$(date +%s)" 2>/dev/null || echo "00000000")"
  _qval="0083;${_qts};ccting-installer;"
  if command -v xattr >/dev/null 2>&1; then
    xattr -w com.apple.quarantine "$_qval" "$INSTALL_DIR/ccting" 2>/dev/null \
      && echo "Quarantine attribute set on $INSTALL_DIR/ccting (Gatekeeper will assess it on first run)" \
      || echo "Note: could not set the quarantine attribute on $INSTALL_DIR/ccting; Gatekeeper assessment skipped (non-fatal)"
  else
    echo "Note: xattr not found; skipping Gatekeeper quarantine tagging (non-fatal)"
  fi
fi

echo ""
"$INSTALL_DIR/ccting" --version || echo "ccting: the installed binary did not run; see $INSTALL_DIR/ccting." >&2

case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    echo ""
    echo "$BIN_DIR is not on your PATH. Add it:"
    echo "  export PATH=\"$BIN_DIR:\$PATH\""
    echo "(put that line in ~/.profile, ~/.bashrc or ~/.zshrc to keep it for new terminals)"
    ;;
esac

# PATH shadow check. Membership above answers "is $BIN_DIR on PATH at all?". This answers "does something
# ELSE win?": PATH order decides which executable runs, so a stale copy earlier on PATH (an old install,
# Homebrew, a cargo install) silently shadows the copy just installed.

# First executable named $1 in PATH order, or empty when none resolves.
path_winner() {
  _pw_name="$1"
  _pw_saved_ifs="$IFS"
  IFS=:
  for _pw_dir in $PATH; do
    # An empty component historically means the current directory; skip it.
    [ -n "$_pw_dir" ] || continue
    if [ -f "$_pw_dir/$_pw_name" ] && [ -x "$_pw_dir/$_pw_name" ]; then
      IFS="$_pw_saved_ifs"
      printf '%s\n' "$_pw_dir/$_pw_name"
      return 0
    fi
  done
  IFS="$_pw_saved_ifs"
  return 0
}

# Warn when the PATH winner for $1 is not the copy this script linked.
warn_if_shadowed() {
  _ws_name="$1"
  _ws_winner="$(path_winner "$_ws_name")"
  if [ -n "$_ws_winner" ] && [ "$_ws_winner" != "$BIN_DIR/$_ws_name" ]; then
    echo ""
    echo "WARNING: another $_ws_name on your PATH shadows this install:"
    echo "  shadowing copy: $_ws_winner"
    echo "  this install:   $BIN_DIR/$_ws_name"
    echo "Running \`$_ws_name\` by name will use the shadowing copy, not the one just installed."
    echo "Fix: remove the other copy"
    echo "  rm \"$_ws_winner\""
    echo "or put $BIN_DIR first on your PATH."
  fi
}

warn_if_shadowed "ccting"
echo ""
echo "Next, optionally: wire the ccting skill into your AI coding harnesses (Claude Code, Codex, Grok Build):"
echo "  ccting install"

#!/bin/sh
set -eu

host=${WINDOWS_HOST:-gammaAI}
repo=${CCTING_CHECKOUT:-$(git rev-parse --show-toplevel)}
sha=$(git -C "$repo" rev-parse --verify "${1:-develop}^{commit}") || exit 2
short=$(printf '%s' "$sha" | cut -c1-12)
url=$(git -C "$repo" remote get-url origin) || exit 2
ref="refs/heads/ci/$short"
# A machine that does not answer in 20 s, or stops answering for 2 minutes, ends the run with exit 2 rather than
# hanging.
ssh_opts="-o BatchMode=yes -o ConnectTimeout=20 -o ServerAliveInterval=30 -o ServerAliveCountMax=4"
# The folder goes under the home of the user ssh logs in as, which the machine names, so no user name is written here.
home=$(ssh $ssh_opts "$host" 'Write-Output $env:USERPROFILE' | tr -d '\r') || exit 2
[ -n "$home" ] || exit 2
remote="$home\\ting-ci\\$short"
out="$repo/target/windows-run/$short"

# The unit and integration groups: every crate's library and binaries, and each test target in a crate's tests/
# except `validation`.
targets=$(git -C "$repo" ls-tree -r --name-only "$sha" crates \
  | sed -n -e 's|^crates/[^/]*/tests/\([^/]*\)\.rs$|\1|p' -e 's|^crates/[^/]*/tests/\([^/]*\)/main\.rs$|\1|p' \
  | grep -v '^validation$' | sort -u | sed 's/^/--test /' | tr '\n' ' ')
check="cargo check --workspace --all-targets --locked"
suite="cargo test --workspace --locked --lib --bins $targets"

# Pushed from a throwaway bare repository that borrows this one's objects (alternates), so the push and the delete
# write nothing in the shared repository: a push from it, even by URL, can make a jj import in an open request folder
# abandon that request's commits.
stage=$(mktemp -d)
trap 'git -C "$stage/push.git" push -q "$url" ":$ref" || echo "windows_run: could not delete $ref on origin"; rm -rf "$stage"' EXIT
objects=$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir)/objects
git init -q --bare "$stage/push.git"
printf '%s\n' "$objects" > "$stage/push.git/objects/info/alternates"
git -C "$stage/push.git" push -q "$url" "$sha:$ref" || exit 2

# The steps on the machine, in PowerShell 5.1. cmd /c does the redirections, which PowerShell 5.1 would write as
# UTF-16.
cat > "$stage/run.ps1" <<EOF
\$ErrorActionPreference = 'Continue'
Set-Location '$remote'
New-Item -ItemType Directory -Force -Path out | Out-Null
git init -q src 2>&1 | Out-Null
git -C src fetch -q '$url' '$ref' 2>&1 | Out-Null
git -C src checkout -q $sha 2>&1 | Out-Null
\$env:CARGO_HOME = '$remote\\cargo-home'
\$env:RUSTUP_HOME = "\$env:USERPROFILE\\.rustup"
# cargo's own git cannot use the machine's GitHub login (gh's credential helper); the git CLI can.
\$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'
Set-Location src
cmd /c "$check > ..\\out\\cargo-check.txt 2>&1"
\$check = \$LASTEXITCODE
cmd /c "$suite --no-fail-fast > ..\\out\\cargo-test.txt 2>&1"
\$test = \$LASTEXITCODE
Set-Content -Encoding ascii -Path ..\\out\\exits.txt -Value "cargo_check=\$check", "cargo_test=\$test"
EOF

# Ship the steps, run, fetch, delete. The machine's folder goes even when a step fails.
ssh $ssh_opts "$host" "New-Item -ItemType Directory -Force -Path '$remote' | Out-Null" || exit 2
COPYFILE_DISABLE=1 tar -c -f - -C "$stage" run.ps1 | ssh $ssh_opts "$host" "tar -x -f - -C '$remote'" || exit 2
rc=0
ssh $ssh_opts "$host" "powershell -NoProfile -ExecutionPolicy Bypass -File '$remote\\run.ps1'" || rc=2
rm -rf "$out"
mkdir -p "$out"
ssh $ssh_opts "$host" "tar -c -f - -C '$remote' out" | tar -x -f - -C "$out" || rc=2
# Messages go through printf '%s': sh's echo reads a Windows path's backslashes as escapes (\t as a tab).
ssh $ssh_opts "$host" "Remove-Item -Recurse -Force '$remote'" ||
  printf '%s\n' "windows_run: could not remove $remote on $host"

exits="$out/out/exits.txt"
if [ ! -f "$exits" ]; then
  printf '%s\n' "windows_run: $short on $host: no result came back"
  exit 2
fi
check_rc=$(sed -n 's/^cargo_check=//p' "$exits" | tr -d '\r')
test_rc=$(sed -n 's/^cargo_test=//p' "$exits" | tr -d '\r')
printf '%s\n' "windows_run: $short on $host: cargo check exit $check_rc, cargo test exit $test_rc"
grep -a -m 20 '^error' "$out/out/cargo-check.txt" | tr -d '\r' || true
grep -a '^test .* FAILED' "$out/out/cargo-test.txt" | tr -d '\r' || true
printf '%s\n' "windows_run: outputs in $out/out"
[ "$rc" = 0 ] || exit "$rc"
[ "$check_rc" = 0 ] && [ "$test_rc" = 0 ] && exit 0
exit 1

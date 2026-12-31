# install.ps1 - ccting Windows installer
#
# Downloads a prebuilt ccting.exe from GitHub Releases and places it on your PATH.
# No compiler or build tools are needed.
#
# Install. Do NOT pipe this script straight into the interpreter (`irm ... | iex`): that runs remote
# code before you can review it or verify its integrity. Download it, review it, then run it locally.
# The TLS 1.2 line is required on Windows PowerShell 5.1, which otherwise negotiates TLS 1.0/1.1 and is
# refused by GitHub. The -ExecutionPolicy Bypass flag is required because Windows blocks script files by
# default; it applies to that one run only and changes no system setting:
#   [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
#   irm https://raw.githubusercontent.com/codedaptive/ting/main/install.ps1 -OutFile install.ps1
#   # review install.ps1, then:
#   powershell -ExecutionPolicy Bypass -File .\install.ps1
#
# Uninstall (removes the binary and its PATH entry):
#   powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall
#
# Or clone the repository and run directly:
#   powershell -ExecutionPolicy Bypass -File .\install.ps1 [-Uninstall] [-Version v1.2.0]
#
# Environment variables (override defaults):
#   CCTING_VERSION      release tag to install (default: latest)
#   CCTING_INSTALL_DIR  folder for the binary (default: %LOCALAPPDATA%\ccting\bin)

[CmdletBinding()]
param(
    [switch]$Uninstall,
    [string]$Version = $env:CCTING_VERSION
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# Windows PowerShell 5.1 negotiates TLS 1.0/1.1 on older .NET; GitHub requires TLS 1.2 and resets the
# connection otherwise. -bor adds 1.2 to whatever is already enabled rather than replacing it.
[Net.ServicePointManager]::SecurityProtocol = `
    [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$REPO        = if ($env:CCTING_REPO) { $env:CCTING_REPO } else { "codedaptive/ting" }
$CCTING_ROOT  = Join-Path $env:LOCALAPPDATA "ccting"
$DEFAULT_INSTALL_DIR = Join-Path $CCTING_ROOT "bin"
$INSTALL_DIR = if ($env:CCTING_INSTALL_DIR) { $env:CCTING_INSTALL_DIR } else { $DEFAULT_INSTALL_DIR }
$BINARY      = Join-Path $INSTALL_DIR "ccting.exe"

# -- PATH helpers ---------------------------------------------------------------------------------

function Add-ToUserPath($dir) {
    # Persist the folder on the user PATH so ccting is callable by name in every future terminal. The
    # [string] cast turns a missing ($null) value into "" on Windows PowerShell 5.1 as well as 7+.
    $current = [string][Environment]::GetEnvironmentVariable("PATH", "User")
    $parts = $current -split ";" | Where-Object { $_ -ne "" }
    if ($parts -notcontains $dir) {
        $newPath = ($parts + $dir) -join ";"
        [Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
        Write-Host "  Added $dir to your user PATH (persists for new terminals)"
    } else {
        Write-Host "  $dir already on your user PATH"
    }

    # Persisting the user PATH does not update the running process. Mirror the folder into this
    # session's PATH too so `ccting` works right away in the same window.
    if (($env:PATH -split ";") -notcontains $dir) {
        $env:PATH = "$env:PATH;$dir"
    }
}

function Remove-FromUserPath($dir) {
    $current = [string][Environment]::GetEnvironmentVariable("PATH", "User")
    $parts = $current -split ";" | Where-Object { $_ -ne "" -and $_ -ne $dir }
    [Environment]::SetEnvironmentVariable("PATH", ($parts -join ";"), "User")
}

# -- PATH shadow check ----------------------------------------------------------------------------
# PATH order decides which executable runs, and Add-ToUserPath appends the install folder, so any
# pre-existing copy earlier on PATH wins. The walk is by hand over $env:Path, deliberately not
# Get-Command: command caching and App Execution Aliases can misreport the effective winner.

# First file named $exeName in $env:Path order, or $null when none exists.
function Get-PathWinner($exeName) {
    foreach ($dir in ($env:Path -split ";")) {
        $clean = $dir.Trim().Trim('"')
        if ([string]::IsNullOrWhiteSpace($clean)) { continue }
        $candidate = Join-Path $clean $exeName
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
    }
    return $null
}

# Warn when the PATH winner for $exeName is not the copy this script installed at $installedPath.
function Warn-IfShadowed($exeName, $installedPath) {
    $winner = Get-PathWinner $exeName
    if (-not $winner) { return }
    $winnerFull    = (Resolve-Path -LiteralPath $winner).ProviderPath
    $installedFull = (Resolve-Path -LiteralPath $installedPath).ProviderPath
    if ($winnerFull -ne $installedFull) {
        Write-Host ""
        Write-Host "WARNING: another $exeName on your PATH shadows this install:" -ForegroundColor Yellow
        Write-Host "  shadowing copy: $winnerFull"
        Write-Host "  this install:   $installedFull"
        Write-Host "Running '$([IO.Path]::GetFileNameWithoutExtension($exeName))' by name will use the shadowing copy, not the"
        Write-Host "one just installed. Fix: remove the other copy"
        Write-Host "  Remove-Item '$winnerFull'"
        Write-Host "or put $INSTALL_DIR first on your PATH."
    }
}

# =================================================================================================
# UNINSTALL
# =================================================================================================

if ($Uninstall) {
    Write-Host "Uninstalling ccting..."

    # `ccting uninstall` removes the harness skill files it wired. Run it before this script deletes the
    # binary; this script never reimplements that.
    if (Test-Path $BINARY) {
        try {
            & $BINARY uninstall
        } catch {
            Write-Warning "Could not run '$BINARY uninstall': $_`nHarness skill files may remain; re-run 'ccting uninstall' if it is still on PATH."
        }
        Remove-Item -Force $BINARY
        Write-Host "  Removed $BINARY"
    } else {
        Write-Warning "ccting.exe not found at $BINARY; harness skill files may remain. Run 'ccting uninstall' if it is still on PATH."
    }

    # Remove only what this script made. With a custom CCTING_INSTALL_DIR (for example C:\Tools) the
    # folder may hold unrelated files, so it is removed only when the binary left it empty, and its
    # parent is never touched.
    if ((Test-Path $INSTALL_DIR) -and -not (Get-ChildItem -Force $INSTALL_DIR)) {
        Remove-Item -Force $INSTALL_DIR
        Write-Host "  Removed $INSTALL_DIR"
    } elseif (Test-Path $INSTALL_DIR) {
        Write-Host "  Left $INSTALL_DIR in place (not empty; removed only ccting.exe)"
    }
    if (($INSTALL_DIR -eq $DEFAULT_INSTALL_DIR) -and (Test-Path $CCTING_ROOT) -and -not (Get-ChildItem -Force $CCTING_ROOT)) {
        Remove-Item -Force $CCTING_ROOT
        Write-Host "  Removed $CCTING_ROOT"
    }
    Remove-FromUserPath $INSTALL_DIR

    Write-Host ""
    Write-Host "ccting removed."
    exit 0
}

# =================================================================================================
# VERIFICATION HELPERS
# =================================================================================================

# The Ed25519 public key for releases, byte-identical to line 2 of distribution/minisign.pub. Verifying
# against an embedded constant, rather than a key fetched over the network, means whoever controls the
# download host cannot substitute a key. The key id is BC4D1E6ABCB5B788; the 42-byte blob is the 2-byte
# algorithm "Ed", the 8-byte key id and the 32-byte Ed25519 public key.
$MINISIGN_PUBKEY_B64 = "RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12"

function Verify-MinisignSignature {
    # Verify the detached minisign Ed25519 signature of checksums.txt.
    #
    # Verification is delegated to the minisign binary (as install.sh does) rather than a .NET Ed25519
    # implementation: .NET's Ed25519 support is not reliably available across the Windows PowerShell
    # install base (Windows PowerShell 5.1 has none). minisign is a single self-contained executable.
    param(
        [string]$ChecksumsFile,
        [string]$SigFile,
        [string]$PubKeyB64
    )

    # Require the minisign binary. If it is missing, bootstrap a hash-pinned copy so the install
    # completes on a clean machine. This only installs the verifier; it never bypasses the check below.
    # The trust anchor is the EMBEDDED public key, not this binary, so a tampered release is still
    # rejected. Verification stays fail-closed: if every bootstrap avenue fails, installation aborts.
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Write-Host "  minisign not found; bootstrapping the verifier..."

        # Best effort first: winget, if the package is in the user's sources. Failures are silenced and
        # the pinned download below is the reliable path.
        if (Get-Command winget -ErrorAction SilentlyContinue) {
            & winget install --id jedisct1.Minisign --exact --source winget `
                --accept-package-agreements --accept-source-agreements --disable-interactivity 2>$null | Out-Null
            # winget shims land on the persisted user PATH but not this process's stale copy: refresh it.
            $env:Path = [System.Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' +
                        [System.Environment]::GetEnvironmentVariable('Path', 'User')
        }

        # Reliable path: download a specific, hash-pinned minisign release over HTTPS. Pinning the
        # version and SHA-256 means a tampered download fails the hash and aborts. The 0.12 win64
        # archive ships native aarch64 and x86_64 builds. To bump minisign, update the URL and
        # $msSha256 together. It is extracted into $tmpDir (removed on exit) and prepended to PATH for
        # this session only.
        if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
            try {
                $msUrl = "https://github.com/jedisct1/minisign/releases/download/0.12/minisign-0.12-win64.zip"
                $msSha256 = "37B600344E20C19314B2E82813DB2BFDCC408B77B876F7727889DBD46D539479"
                $msZip = Join-Path $tmpDir "minisign-win64.zip"
                $msDir = Join-Path $tmpDir "minisign-bin"
                Invoke-WebRequest -Uri $msUrl -OutFile $msZip -UseBasicParsing
                # Fail closed on a hash mismatch: never run an unverified verifier.
                $got = (Get-FileHash -Path $msZip -Algorithm SHA256).Hash
                if ($got -ne $msSha256) {
                    throw "minisign archive SHA-256 mismatch (expected $msSha256, got $got)"
                }
                Expand-Archive -Path $msZip -DestinationPath $msDir -Force
                # The archive carries aarch64/ and x86_64/ folders: pick the build for this machine,
                # falling back to whatever is present.
                $arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or
                            $env:PROCESSOR_ARCHITEW6432 -eq 'ARM64') { 'aarch64' } else { 'x86_64' }
                $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe |
                         Where-Object { $_.FullName -like "*$arch*" } | Select-Object -First 1
                if (-not $msExe) {
                    $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe | Select-Object -First 1
                }
                if ($msExe) { $env:Path = "$($msExe.DirectoryName);$env:Path" }
            } catch {
                Write-Host "  minisign bootstrap failed: $($_.Exception.Message)"
            }
        }
    }

    # Fail closed if minisign is still unavailable. Remove $tmpDir first so the partial download does
    # not linger in %TEMP%.
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
        Write-Error "ccting: release signature verification requires the minisign binary."
        Write-Error "ccting: automatic install via winget was unavailable or failed. Install it manually:"
        Write-Error "  winget install minisign      (Windows 10/11 Package Manager)"
        Write-Error "  scoop install minisign       (Scoop package manager)"
        Write-Error "  choco install minisign       (Chocolatey)"
        Write-Error "  https://jedisct1.github.io/minisign/ (direct download, zero dependencies)"
        Write-Error "ccting: minisign verifies the Ed25519 release signature; do not bypass this check."
        exit 1
    }

    # Write the embedded public key to a temp file in minisign's .pub format, removed in `finally`.
    $tmpPubKey = Join-Path $env:TEMP "ccting-pubkey-$([System.IO.Path]::GetRandomFileName()).pub"
    try {
        $pubKeyContent = "untrusted comment: minisign public key BC4D1E6ABCB5B788`n$PubKeyB64`n"
        [System.IO.File]::WriteAllText($tmpPubKey, $pubKeyContent, [System.Text.Encoding]::ASCII)

        # -V = verify, -p = public key file, -m = signed file, -x = detached signature
        $result = & minisign -V -p $tmpPubKey -m $ChecksumsFile -x $SigFile 2>&1
        if ($LASTEXITCODE -ne 0) {
            Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
            Write-Error "ccting: minisign signature verification FAILED for checksums.txt."
            Write-Error "ccting: the release may have been tampered with; do not proceed."
            Write-Error $result
            exit 1
        }
    } finally {
        Remove-Item -Force $tmpPubKey -ErrorAction SilentlyContinue
    }

    Write-Host "  Signature OK (checksums.txt Ed25519 verified)"
}

function Verify-Checksum {
    # Verify the SHA-256 digest of a downloaded asset against checksums.txt. Fails closed on a mismatch
    # or when the asset is absent from checksums.txt.
    param(
        [string]$File,
        [string]$ChecksumsFile,
        [string]$AssetName
    )

    $lines = Get-Content $ChecksumsFile -Encoding UTF8
    $expected = $null
    foreach ($line in $lines) {
        # checksums.txt format: "<sha256hex>  <filename>" (two spaces, GNU sha256sum style)
        $parts = $line -split '\s+'
        if ($parts.Count -ge 2 -and $parts[-1] -eq $AssetName) {
            $expected = $parts[0]
            break
        }
    }
    if (-not $expected) {
        Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
        Write-Error "ccting: no checksum entry found for '$AssetName' in checksums.txt."
        exit 1
    }

    $hash = (Get-FileHash $File -Algorithm SHA256).Hash.ToLower()
    if ($hash -ne $expected.ToLower()) {
        Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
        Write-Error "ccting: SHA-256 checksum mismatch for $AssetName."
        Write-Error "  expected: $expected"
        Write-Error "  actual:   $hash"
        exit 1
    }
    Write-Host "  Checksum OK ($AssetName)"
}

# =================================================================================================
# INSTALL
# =================================================================================================

# 1. Resolve the version.
if (-not $Version) {
    Write-Host "Resolving latest version..."
    try {
        $rel = Invoke-RestMethod "https://api.github.com/repos/$REPO/releases/latest"
        $Version = $rel.tag_name
    } catch {
        Write-Error "Could not resolve the latest version. Set `$env:CCTING_VERSION or pass -Version."
        exit 1
    }
}
# Release tags are v-prefixed: accept a bare 1.2.0 too.
if (-not $Version.StartsWith("v")) { $Version = "v$Version" }
# The version goes into download URLs and file names: hold it to the release-tag shape.
if ($Version -notmatch '^v[0-9]+(\.[0-9]+){2}(-[0-9A-Za-z.-]+)?$') {
    Write-Error "ccting: '$Version' is not a release version (expected vMAJOR.MINOR.PATCH, for example v1.2.0)."
    exit 1
}

# 2. Download. PROCESSOR_ARCHITEW6432 catches an x86-emulated shell on an ARM64 machine.
$machineArch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
$arch    = if ($machineArch -eq "ARM64") { "arm64" } else { "x64" }
$asset   = "ccting-${Version}-windows-${arch}.zip"
$url     = "https://github.com/$REPO/releases/download/$Version/$asset"
$tmpDir  = Join-Path $env:TEMP "ccting-install-$([System.IO.Path]::GetRandomFileName())"
New-Item -ItemType Directory -Force $tmpDir | Out-Null

Write-Host "Installing ccting $Version (windows-$arch)..."
try {
    Invoke-WebRequest $url -OutFile (Join-Path $tmpDir $asset)
} catch {
    Write-Error "Download failed: $url`n$_"
    Remove-Item -Recurse -Force $tmpDir
    exit 1
}

# 3. Verify integrity BEFORE extracting. Each step fails closed:
#      a. Download checksums.txt and its detached Ed25519 signature.
#      b. Verify the minisign signature: checksums.txt came from the maintainers and was not swapped
#         in transit. The trust root is the key embedded above, not one fetched over the network.
#      c. Verify the SHA-256 of the zip against checksums.txt.
$checksumsUrl = "https://github.com/$REPO/releases/download/$Version/checksums.txt"
$sigUrl       = "https://github.com/$REPO/releases/download/$Version/checksums.txt.minisig"
try {
    Invoke-WebRequest $checksumsUrl -OutFile (Join-Path $tmpDir "checksums.txt")
} catch {
    Write-Error "ccting: download failed: $checksumsUrl`n$_"
    Remove-Item -Recurse -Force $tmpDir
    exit 1
}
try {
    Invoke-WebRequest $sigUrl -OutFile (Join-Path $tmpDir "checksums.txt.minisig")
} catch {
    Write-Error "ccting: download failed: $sigUrl`n$_"
    Remove-Item -Recurse -Force $tmpDir
    exit 1
}

Write-Host "Verifying release signature..."
Verify-MinisignSignature `
    -ChecksumsFile (Join-Path $tmpDir "checksums.txt") `
    -SigFile       (Join-Path $tmpDir "checksums.txt.minisig") `
    -PubKeyB64     $MINISIGN_PUBKEY_B64

Write-Host "Verifying archive checksum..."
Verify-Checksum `
    -File          (Join-Path $tmpDir $asset) `
    -ChecksumsFile (Join-Path $tmpDir "checksums.txt") `
    -AssetName     $asset

# Extract AFTER both checks pass.
Expand-Archive (Join-Path $tmpDir $asset) -DestinationPath $tmpDir -Force
if (-not (Test-Path (Join-Path $tmpDir "ccting.exe"))) {
    Write-Error "Archive did not contain ccting.exe"
    Remove-Item -Recurse -Force $tmpDir
    exit 1
}

# Authenticode check, on top of the minisign and SHA-256 checks above (which are the trust root on
# Windows). Three outcomes, handled apart so a tampered signature is never downgraded to a warning:
#   Valid     - a trusted signature is present and intact: OK.
#   NotSigned - the release was published without Authenticode signing; integrity is already
#               established by the verified minisign signature and checksum. Non-fatal.
#   anything else (HashMismatch, NotTrusted, ...) - a signature IS present but INVALID: the binary was
#               tampered with or re-signed. Fatal.
# Get-AuthenticodeSignature has its own narrow try/catch for the cmdlet being unavailable (an old
# PowerShell); it must not wrap the fatal branch, or the abort would be swallowed.
$exePath = Join-Path $tmpDir "ccting.exe"
$sig = $null
try {
    $sig = Get-AuthenticodeSignature $exePath -ErrorAction Stop
} catch {
    Write-Warning "ccting: Authenticode check unavailable; relying on the verified minisign signature."
    $sig = $null
}
if ($null -ne $sig) {
    switch ($sig.Status) {
        "Valid" {
            Write-Host "  Authenticode OK (ccting.exe, $($sig.SignerCertificate.Subject))"
        }
        "NotSigned" {
            Write-Host "  ccting.exe is not Authenticode-signed; integrity verified via minisign and SHA-256."
        }
        default {
            Write-Error "ccting: Authenticode signature INVALID for ccting.exe (status: $($sig.Status))."
            Write-Error "ccting: the binary may have been tampered with; do not proceed."
            Remove-Item -Recurse -Force $tmpDir
            exit 1
        }
    }
}

New-Item -ItemType Directory -Force $INSTALL_DIR | Out-Null

# Stop a running ccting before overwriting it: Windows locks a running .exe, so reinstalling over a live
# one would fail the copy with a sharing violation.
Get-Process -Name "ccting" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 400

Copy-Item -Force $exePath $BINARY
Write-Host "  Installed $BINARY"

Remove-Item -Recurse -Force $tmpDir

# 4. Add the install folder to the user PATH so `ccting` is callable by name. Windows has no convenient
#    unprivileged symlink, so the real folder goes on PATH.
Add-ToUserPath $INSTALL_DIR

Write-Host ""
Write-Host "ccting $Version installed."
Write-Host ""
& $BINARY --version
Write-Host ""

# ccting is on the persisted user PATH (every new terminal) and on THIS session's PATH. Verify, and if
# some environment policy stopped the PATH update from taking, say exactly how to fix it.
if (Get-Command ccting -ErrorAction SilentlyContinue) {
    Write-Host "'ccting' is on your PATH and ready to use in this terminal."
} else {
    Write-Host "'ccting' is not resolving in this terminal yet. To use it:"
    Write-Host "  - open a NEW terminal ($INSTALL_DIR was added to your user PATH), or"
    Write-Host "  - run it by full path right now:  $BINARY --version"
}

Warn-IfShadowed "ccting.exe" $BINARY

Write-Host ""
Write-Host "Next, optionally: wire the ccting skill into your AI coding harnesses (Claude Code, Codex, Grok Build):"
Write-Host "  ccting install"

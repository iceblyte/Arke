[CmdletBinding()]
param(
    [string]$Version,
    [string]$OutputDirectory,
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($OutputDirectory)) {
    $OutputDirectory = Join-Path $root 'dist'
}
if ([string]::IsNullOrWhiteSpace($Version)) {
    $cargo = Get-Content -LiteralPath (Join-Path $root 'Cargo.toml') -Raw
    $match = [regex]::Match($cargo, '(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"')
    if (-not $match.Success) { throw 'Could not read [workspace.package] version from Cargo.toml.' }
    $Version = $match.Groups[1].Value
}
if ($Version -notmatch '^\d+\.\d+\.\d+$') {
    throw "Version must be three numbers, got: $Version"
}

$release = Get-Content -LiteralPath (Join-Path $root 'release.toml') -Raw
$repoMatch = [regex]::Match($release, '(?m)^\s*repo\s*=\s*"([^"]+)"')
if (-not $repoMatch.Success) { throw 'Could not read repo from release.toml.' }
$releaseRepo = $repoMatch.Groups[1].Value

Push-Location $root
try {
    if (-not $SkipBuild) {
        $commit = (& git rev-parse --short=8 HEAD).Trim()
        if ([string]::IsNullOrWhiteSpace($commit)) { throw 'Could not read the current git commit.' }
        $toolchain = Get-Content -LiteralPath (Join-Path $root 'rust-toolchain.toml') -Raw
        $channel = [regex]::Match($toolchain, '(?m)^channel\s*=\s*"([^"]+)"').Groups[1].Value
        if ([string]::IsNullOrWhiteSpace($channel)) { throw 'Could not read rust-toolchain.toml channel.' }
        $env:RUSTUP_TOOLCHAIN = "$channel-x86_64-pc-windows-msvc"
        $env:ARKE_VERSION = $Version
        $env:ARKE_CHANNEL = 'stable'
        $env:ARKE_COMMIT = $commit
        $env:ARKE_RELEASES_REPO = $releaseRepo
        & cargo build --locked --release -p arke-app --bin arke
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE." }
    }

    $targetDir = if ([string]::IsNullOrWhiteSpace($env:CARGO_TARGET_DIR)) {
        Join-Path $root 'target'
    } elseif ([IO.Path]::IsPathRooted($env:CARGO_TARGET_DIR)) {
        $env:CARGO_TARGET_DIR
    } else {
        Join-Path $root $env:CARGO_TARGET_DIR
    }
    $exe = Join-Path $targetDir 'release\arke.exe'
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
        throw "Release executable not found: $exe"
    }

    New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
    $folderName = "arke-v$Version-windows-x64"
    $stageRoot = Join-Path $root 'build'
    $stage = Join-Path $stageRoot $folderName
    if (Test-Path -LiteralPath $stage) {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
    New-Item -ItemType Directory -Path $stage -Force | Out-Null
    Copy-Item -LiteralPath $exe -Destination (Join-Path $stage 'arke.exe')
    # The marker switches Arke into portable mode: all data goes to the `data` folder beside the exe.
    New-Item -ItemType File -Path (Join-Path $stage 'portable') -Force | Out-Null
    foreach ($name in 'LICENSE', 'NOTICE', 'THIRD_PARTY_NOTICES.md', 'THIRD_PARTY_LICENSES.md') {
        Copy-Item -LiteralPath (Join-Path $root $name) -Destination (Join-Path $stage $name)
    }

    $zipPath = Join-Path $OutputDirectory "$folderName.zip"
    $sourceZip = Join-Path $OutputDirectory "arke-v$Version-source.zip"
    if (Test-Path -LiteralPath $zipPath) { Remove-Item -LiteralPath $zipPath -Force }
    if (Test-Path -LiteralPath $sourceZip) { Remove-Item -LiteralPath $sourceZip -Force }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $stage,
        $zipPath,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $true
    )

    & git archive --format=zip "--prefix=arke-v$Version/" -o $sourceZip HEAD
    if ($LASTEXITCODE -ne 0) { throw "git archive failed with exit code $LASTEXITCODE." }

    foreach ($artifact in $zipPath, $sourceZip) {
        $hash = (Get-FileHash -LiteralPath $artifact -Algorithm SHA256).Hash.ToLowerInvariant()
        Write-Host "done: $artifact"
        Write-Host "  SHA-256: $hash"
    }
}
finally {
    Pop-Location
}

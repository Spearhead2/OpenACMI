# Builds the Windows release package from a built executable:
#
#   dist/OpenACMI-v<version>-windows-x64.zip
#   dist/release-notes.md
#
# The zip holds one folder with OpenACMI.exe, the tracked assets and the
# documents. The updater in the program depends on this layout and on the
# zip's name. The notes are this version's section of CHANGELOG.md with the
# download instructions above it and the zip's SHA-256 below.
#
# Run from anywhere, after `cargo build --release -p openacmi`:
#
#   pwsh tools/package.ps1
#
# The release workflow runs it for every version tag.

param(
    # The built program.
    [string]$Exe = "target/release/openacmi.exe",
    # Where the zip and the notes go.
    [string]$OutDir = "dist"
)

$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)

$manifest = Get-Content Cargo.toml -Raw
if ($manifest -notmatch '(?m)^version = "([^"]+)"') { throw "No version in Cargo.toml" }
$version = $Matches[1]
$name = "OpenACMI-v$version-windows-x64"

if (-not (Test-Path $Exe)) { throw "$Exe is not built: run cargo build --release -p openacmi" }

# This version's section of the changelog, without its heading.
$section = New-Object System.Collections.Generic.List[string]
$inside = $false
foreach ($line in Get-Content CHANGELOG.md) {
    if ($line.StartsWith("## [v$version]")) { $inside = $true; continue }
    if ($inside -and ($line -eq "---" -or $line.StartsWith("## ["))) { break }
    if ($inside) { $section.Add($line) }
}
$changes = ($section -join "`n").Trim()
if (-not $changes) { throw "CHANGELOG.md has no section for v$version" }

New-Item -ItemType Directory -Force $OutDir | Out-Null
$stage = Join-Path $OutDir $name
$zip = Join-Path $OutDir "$name.zip"
foreach ($old in $stage, $zip) {
    if (Test-Path $old) { Remove-Item -Recurse -Force $old }
}
New-Item -ItemType Directory $stage | Out-Null

# Only what git tracks: no stray files from a working folder. The icon is
# already inside the executable.
$files = @(git ls-files assets | Where-Object { $_ -notlike "assets/icon.*" })
if ($LASTEXITCODE -ne 0 -or $files.Count -eq 0) { throw "git ls-files found no assets" }
$files += "CHANGELOG.md", "LICENSE", "LogoWide.png", "README.md", "samples/demo.acmi", "docs/screenshot.png"
foreach ($file in $files) {
    $target = Join-Path $stage $file
    New-Item -ItemType Directory -Force (Split-Path -Parent $target) | Out-Null
    Copy-Item -LiteralPath $file -Destination $target
}
Copy-Item -LiteralPath $Exe -Destination (Join-Path $stage "OpenACMI.exe")

Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal
Remove-Item -Recurse -Force $stage
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()

$notes = @"
## Download

**``$name.zip``** below, or, if you already have OpenACMI v0.3.0 or later, choose **Update** in the notice that appears when it starts. Unzip it anywhere and run ``OpenACMI.exe``, keeping the ``assets`` folder beside it. Your settings carry over.

Requires Windows 10 or 11 (64-bit) and a GPU with DirectX 12 or Vulkan. Windows may warn that the program is from an unknown publisher, because the executable is not code-signed.

## Changes

$changes

## 3D models

The release contains generic shapes only. For real aircraft, point *File › 3D Model Folder…* at a folder of models named the way Tacview names them. See the [README](https://github.com/Spearhead2/OpenACMI#3d-models).

SHA-256 of the zip: ``$hash``
"@
Set-Content -Path (Join-Path $OutDir "release-notes.md") -Value $notes -Encoding utf8

$size = [math]::Round((Get-Item $zip).Length / 1MB, 1)
Write-Host "$zip ($size MB, $($files.Count + 1) files)"
Write-Host "sha256 $hash"

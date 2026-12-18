<#
.SYNOPSIS
Builds the per-version portable Windows and macOS bundles, adds the release
README to each, and archives them as .zip.rar files.

.DESCRIPTION
Downloads the published Companion portable EXE, the macOS universal app and
the skin package of the same version, stages them with a version-specific
README, makes one ZIP per platform and wraps each ZIP in a RAR archive:

  Hollyman-Skin-Windows <display> Port.zip.rar
  Hollyman-Skin-MacOs <display>.zip.rar

<display> is "Alpha 12" for 2.0.0-alpha.12, or the version itself otherwise.
RAR creation needs WinRAR's Rar.exe (default C:\Program Files\WinRAR\Rar.exe).

.EXAMPLE
./scripts/Package-Portables.ps1 -Version 2.0.0-alpha.12
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidatePattern('\A[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z]+(\.[0-9A-Za-z]+)*)?\z')]
    [string]$Version,

    [string]$Repo = 'Holymanrepo/hollyman-skin',
    [string]$RarPath = 'C:\Program Files\WinRAR\Rar.exe'
)

$ErrorActionPreference = 'Stop'

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$out = Join-Path $repoRoot "dist/$Version/portables"
$download = Join-Path $out 'download'
$work = Join-Path $out 'work'

if (-not (Test-Path -LiteralPath $RarPath -PathType Leaf)) {
    throw "Rar.exe not found at '$RarPath'. Install WinRAR (7-Zip cannot create RAR archives) or pass -RarPath."
}
$gh = (Get-Command gh -ErrorAction SilentlyContinue)
if (-not $gh) { throw 'The GitHub CLI (gh) is required to download the release assets.' }

if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
New-Item -ItemType Directory -Force -Path $download, $work | Out-Null

# "Alpha 12" for 2.0.0-alpha.12, otherwise the version as written.
$display = if ($Version -match '-alpha\.(\d+)$') { "Alpha $($Matches[1])" } else { $Version }
$appTag = "app-v$Version"
$filesTag = "files-$Version"

Write-Host "Downloading $Version release assets from $Repo..."
& gh release download $appTag --repo $Repo --pattern 'Hollyman-Skin-Companion-*-portable.exe' --dir $download --clobber
& gh release download $appTag --repo $Repo --pattern 'Hollyman.Skin.Companion_universal.app.tar.gz' --dir $download --clobber
& gh release download $filesTag --repo $Repo --pattern "hollyman-27-skin-$Version.zip" --dir $download --clobber
if ($LASTEXITCODE -ne 0) { throw 'Could not download one of the release assets.' }

# Version-specific README: release notes from CHANGELOG.md plus the fixed steps.
$changelog = Join-Path $repoRoot 'CHANGELOG.md'
$notes = @()
$on = $false
foreach ($line in Get-Content -LiteralPath $changelog) {
    if ($line -match "^## \[$([regex]::Escape($Version))\]") { $on = $true; continue }
    if ($on -and $line -match '^## \[') { break }
    if ($on) { $notes += $line }
}
$notesText = ($notes -join "`n").Trim()
if (-not $notesText) { $notesText = "Hollyman Skin Companion $Version. See https://github.com/$Repo/releases/tag/$appTag." }

$readme = @"
# Hollyman Skin Companion $Version · Portable

Release: https://github.com/$Repo/releases/tag/$appTag

## What's new

$notesText

## Windows (portable)

1. Keep this folder together: `hollyman-companion.exe` plus the `skin` folder.
2. Double-click `hollyman-companion.exe` (no installer, no admin rights).
3. In Companion press **Install** the first time.

## macOS (universal)

1. Open `Hollyman Skin Companion.app` from this folder (Intel & Apple Silicon).
2. If macOS warns that the app is unsigned, run once in Terminal:
   `xattr -cr "Hollyman Skin Companion.app"`
3. In Companion press **Install** the first time.

## After installing

1. Close Football Manager 27 and Companion before replacing files.
2. Companion → **Extras → Auto-Scan & Configure All** and wait for it to finish.
3. FM27 → **Preferences → Reset → Clear Cache**.
4. FM27 → **Preferences → Interface → Reload Skin** (restart FM once if needed).

## Undo / rollback

- Companion → **Settings → Restore original bundles** (keeps the skin folder)
  or **Uninstall** (also removes the files Companion placed).
- The original game bundles stay in `%LOCALAPPDATA%\Hollyman Skin Companion\backups`
  with their SHA-256 names; `state.json` records which file they belong to.
- Old Companion builds are `hollyman-companion.exe.bak-*` in the same folder;
  copy the wanted one over `hollyman-companion.exe` to go back.
- In FM27, switch to the default skin in Preferences if Hollyman Skin is still
  selected, then Clear Cache → Reload Skin again.

## Languages

The Companion UI and this release's Guide are available in English, Turkish,
German, Spanish, French, Italian and Portuguese. The full booklet is
`docs/UPDATE-BOOKLET.md` in the repository.
"@

$readmePath = Join-Path $work 'README.md'
Set-Content -LiteralPath $readmePath -Value $readme -Encoding utf8

# Windows stage: portable EXE + bundled skin resources.
$winStage = Join-Path $work "Hollyman-Skin-Windows $display Port"
New-Item -ItemType Directory -Force -Path $winStage | Out-Null
$portable = Get-ChildItem -LiteralPath $download -Filter '*portable.exe' | Select-Object -First 1
if (-not $portable) { throw 'The Windows portable EXE was not downloaded.' }
Copy-Item $portable.FullName (Join-Path $winStage 'hollyman-companion.exe') -Force
Expand-Archive -LiteralPath (Join-Path $download "hollyman-27-skin-$Version.zip") -DestinationPath (Join-Path $work 'skin-unpack') -Force
Copy-Item (Join-Path $work 'skin-unpack/hollyman-27') (Join-Path $winStage 'skin') -Recurse -Force
$webview = Join-Path $repoRoot 'dist/WebView2Loader.dll'
if (Test-Path -LiteralPath $webview) { Copy-Item $webview $winStage -Force }
Copy-Item $readmePath $winStage -Force

# macOS stage: universal .app from the updater tarball.
$macStage = Join-Path $work "Hollyman-Skin-MacOs $display"
New-Item -ItemType Directory -Force -Path $macStage | Out-Null
$macUnpack = Join-Path $work 'mac-unpack'
New-Item -ItemType Directory -Force -Path $macUnpack | Out-Null
& tar -xzf (Join-Path $download 'Hollyman.Skin.Companion_universal.app.tar.gz') -C $macUnpack
if ($LASTEXITCODE -ne 0) { throw 'Could not extract the macOS app tarball.' }
$app = Get-ChildItem -LiteralPath $macUnpack -Filter '*.app' -Directory | Select-Object -First 1
if (-not $app) { throw 'The macOS .app bundle was not found in the tarball.' }
Copy-Item $app.FullName (Join-Path $macStage $app.Name) -Recurse -Force
Copy-Item $readmePath $macStage -Force

# ZIP each stage, then wrap the ZIP in the requested .zip.rar archive.
$results = @()
foreach ($stage in @($winStage, $macStage)) {
    $zip = "$stage.zip"
    Compress-Archive -Path $stage -DestinationPath $zip -Force
    $rar = "$zip.rar"
    & $RarPath a -idq -ep1 -m0 "$rar" "$zip"
    if ($LASTEXITCODE -ne 0) { throw "Rar.exe failed for $rar" }
    & $RarPath t -idq "$rar"
    if ($LASTEXITCODE -ne 0) { throw "RAR integrity test failed for $rar" }
    $results += Get-Item $rar
}

Write-Host "Portable packages for ${Version}:"
$results | ForEach-Object {
    "{0}  {1} bytes  {2}" -f $_.Name, $_.Length, (Get-FileHash $_.FullName -Algorithm SHA256).Hash
}

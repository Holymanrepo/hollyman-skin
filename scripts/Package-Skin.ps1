<#
.SYNOPSIS
Packages Hollyman Skin into clean distributable ZIP archives for Windows & macOS
(both manual drag-and-drop and Companion release staging).

.EXAMPLE
./scripts/Package-Skin.ps1 -Version 1.0.0
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidatePattern('\A[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z]+(\.[0-9A-Za-z]+)*)?\z')]
    [string]$Version
)

. (Join-Path $PSScriptRoot 'Common.ps1')

$skinSrc = Get-SkinRoot
$dist = Join-Path $RepoRoot "dist/$Version"
if (Test-Path -LiteralPath $dist) { Remove-Item -LiteralPath $dist -Recurse -Force }

foreach ($plat in @('win', 'mac')) {
    $targetSkin = Join-Path $dist "$plat/skin/hollyman-27"
    New-Item -ItemType Directory -Force -Path $targetSkin | Out-Null
    Copy-Item -Recurse -Force (Join-Path $skinSrc '*') $targetSkin
    New-Item -ItemType Directory -Force -Path (Join-Path $dist "$plat/bundles") | Out-Null
}

# Build manual cross-platform ZIPs (extracting directly into FM27 skins/ creates skins/hollyman-27/skin.json)
$winZip = Join-Path $dist "HollymanSkin-$Version-WIN.zip"
$macZip = Join-Path $dist "HollymanSkin-$Version-MAC.zip"
$skinOnlyZip = Join-Path $dist "hollyman-27-skin-$Version.zip"

Compress-Archive -Path (Join-Path $dist 'win/skin/hollyman-27') -DestinationPath $winZip -Force
Compress-Archive -Path (Join-Path $dist 'mac/skin/hollyman-27') -DestinationPath $macZip -Force
Compress-Archive -Path (Join-Path $dist 'win/skin/hollyman-27') -DestinationPath $skinOnlyZip -Force

Write-Host "Staged Hollyman Skin $Version at: $dist"
Get-ChildItem -File $dist | Select-Object Name, Length | Format-Table -AutoSize

<#
.SYNOPSIS
Publishes a staged pure-skin Hollyman Skin release to https://github.com/Holymanrepo/hollyman-skin.

.EXAMPLE
./scripts/Package-Skin.ps1 -Version 1.0.0
./scripts/Publish-Release.ps1 -Version 1.0.0 -GameBuild 27.2.0 -DryRun
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidatePattern('\A[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z]+(\.[0-9A-Za-z]+)*)?\z')]
    [string]$Version,

    [string]$GameBuild = '27.2.0',
    [string]$Date,
    [ValidateSet('Win', 'Mac')]
    [string[]]$Platform = @('Win', 'Mac'),
    [switch]$Fresh,
    [string]$MinApp = '1.0.0',
    [string]$Repo = 'Holymanrepo/hollyman-skin',
    [string]$KeyPath = (Join-Path $HOME '.hollyman-skin/keys/manifest.key'),
    [switch]$DryRun
)

. (Join-Path $PSScriptRoot 'Common.ps1')

$dist = Join-Path $RepoRoot "dist/$Version"
if (-not (Test-Path -LiteralPath $dist -PathType Container)) {
    throw "No staged release at '$dist'. Run ./scripts/Package-Skin.ps1 -Version $Version first."
}
if (-not (Test-Path -LiteralPath $KeyPath -PathType Leaf)) {
    throw "No Ed25519 signing key at '$KeyPath'. Generate one with: hollyman-cli keygen --out ~/.hollyman-skin/keys"
}
if (-not $Date) { $Date = (Get-Date).ToUniversalTime().ToString('yyyy-MM-dd') }

$cli = Get-HollymanCli -Rebuild
$work = Join-Path $RepoRoot ".publish/$Version"
if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
New-Item -ItemType Directory -Path $work | Out-Null

$live = Join-Path $RepoRoot 'channels/stable.json'
$manifest = Join-Path $work 'stable.json'
$uploadsFile = Join-Path $work 'uploads.json'
$changelog = Join-Path $RepoRoot 'CHANGELOG.md'

$arguments = @(
    'build-manifest',
    '--version', $Version,
    '--date', $Date,
    '--repo', $Repo,
    '--min-app', $MinApp,
    '--dist', $dist,
    '--work-dir', $work,
    '--baselines', (Join-Path $RepoRoot 'baselines'),
    '--changelog', $changelog,
    '--out', $manifest,
    '--uploads', $uploadsFile,
    '--game-build', $GameBuild
)
foreach ($name in $Platform) { $arguments += @('--platform', $name.ToLowerInvariant()) }
if (-not $Fresh -and (Test-Path -LiteralPath $live -PathType Leaf)) { $arguments += @('--previous', $live) }

Invoke-Cli -Cli $cli @arguments
Invoke-Cli -Cli $cli sign $manifest --key $KeyPath
Invoke-Cli -Cli $cli verify $manifest

if ($DryRun) {
    Write-Host "Dry run OK. Signed manifest written to: $manifest"
    return
}

Push-Location $RepoRoot
try {
    & gh auth status | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'gh is not signed in. Run: gh auth login' }

    $uploads = @(Get-Content -LiteralPath $uploadsFile -Raw | ConvertFrom-Json)
    $mainTag = "v$Version"
    $filesTag = "files-$Version"

    foreach ($group in $uploads | Group-Object tag) {
        $tag = $group.Name
        $files = @($group.Group | ForEach-Object { $_.path })
        & gh release view $tag --repo $Repo *> $null
        if ($LASTEXITCODE -ne 0) {
            & gh release create $tag --repo $Repo --title "Hollyman Skin $Version ($tag)" --notes "Hollyman Skin $Version release assets for Windows & macOS."
        }
        & gh release upload $tag --repo $Repo @files --clobber
    }

    Copy-Item -LiteralPath $manifest -Destination $live -Force
    Copy-Item -LiteralPath "$manifest.sig" -Destination "$live.sig" -Force
    & git add channels/stable.json channels/stable.json.sig
    & git commit -m "release: publish hollyman skin $Version"
    & git push
    Write-Host "Published Hollyman Skin $Version to https://github.com/$Repo"
} finally {
    Pop-Location
}

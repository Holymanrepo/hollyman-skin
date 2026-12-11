$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path

function Get-SkinRoot {
    param([string]$SkinRoot)
    $candidates = @()
    if ($SkinRoot) { $candidates += $SkinRoot }
    if ($env:HOLLYMAN_SKIN_SOURCE) { $candidates += $env:HOLLYMAN_SKIN_SOURCE }
    $candidates += (Join-Path $RepoRoot 'skin\hollyman-27')
    foreach ($c in $candidates) {
        if (Test-Path -LiteralPath (Join-Path $c 'skin.json') -PathType Leaf) {
            return (Resolve-Path $c).Path
        }
    }
    throw "Could not find skin/hollyman-27/skin.json. Pass -SkinRoot or set HOLLYMAN_SKIN_SOURCE."
}

function Get-HollymanCli {
    param([switch]$Rebuild)
    $exeName = if ($IsWindows -or $env:OS -eq 'Windows_NT') { 'hollyman-cli.exe' } else { 'hollyman-cli' }
    $cli = Join-Path $RepoRoot "app/target/release/$exeName"
    if ($Rebuild -or -not (Test-Path -LiteralPath $cli -PathType Leaf)) {
        Push-Location (Join-Path $RepoRoot 'app')
        try {
            & cargo build --release --package hollyman-cli
            if ($LASTEXITCODE -ne 0) { throw 'Could not build hollyman-cli.' }
        } finally {
            Pop-Location
        }
    }
    return $cli
}

function Invoke-Cli {
    param([string]$Cli, [Parameter(ValueFromRemainingArguments)][string[]]$CliArgs)
    & $Cli @CliArgs
    if ($LASTEXITCODE -ne 0) { throw "hollyman-cli exited with code $LASTEXITCODE." }
}

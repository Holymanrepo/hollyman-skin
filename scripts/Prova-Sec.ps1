param(
  [string]$Tema = "hollyman-crown-gold",
  [switch]$Liste
)

$ErrorActionPreference = "Stop"
$pyScript = Join-Path $PSScriptRoot "prova_sec.py"
if ($Liste) {
  & py -3.14 $pyScript "--list"
} else {
  & py -3.14 $pyScript $Tema
}

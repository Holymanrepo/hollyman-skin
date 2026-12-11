param(
  [ValidateSet("hollyman", "frankenstein", "fenerbahce120", "galatasaray", "besiktas", "trabzonspor")]
  [string]$Tema = "fenerbahce120"
)

$ErrorActionPreference = "Stop"
$src = "d:\yenı tema denemesı\hollyman-skin\skin\hollyman-27"
$dst = Join-Path ([Environment]::GetFolderPath('MyDocuments')) "Sports Interactive\Football Manager 27\skins\hollyman-27"

# Ensure local skin folder has all latest v1.1.4 prova files (without touching GitHub)
if (-not (Test-Path $dst)) { New-Item -ItemType Directory -Force -Path $dst | Out-Null }
Copy-Item -Recurse -Force "$src\*" $dst

$presets = @{
  hollyman = @{
    Name="Hollyman Crown Gold"; Slug="hollyman-crown-gold"; Bg="assets/hollyman-menu-bg.png"
    BgDark="#040914"; BgMain="#060e1f"; SurfDark="#0a152b"; Surf="#0d1b35"; SurfRaised="#142544"; SurfLight="#1c3157"; SurfHover="#253e6b"
    Pri="#ffc800"; Sec="#ffffff"; OnPri="#060e1f"; Pr="255, 200, 0"; Sr="255, 255, 255"; Br="6, 14, 31"
  }
  frankenstein = @{
    Name="Frankenstein — Fenerbahce"; Slug="frankenstein-fenerbahce"; Bg="assets/frankenstein-menu-bg.png"
    BgDark="#04091a"; BgMain="#07102b"; SurfDark="#0c1840"; Surf="#112359"; SurfRaised="#183178"; SurfLight="#21429e"; SurfHover="#2b54c4"
    Pri="#ffd400"; Sec="#ffffff"; OnPri="#050c21"; Pr="255, 212, 0"; Sr="255, 255, 255"; Br="7, 16, 43"
  }
  fenerbahce120 = @{
    Name="Fenerbahce 120. Yil"; Slug="fenerbahce-kadikoy"; Bg="assets/fenerbahce-120-menu-bg.png"
    BgDark="#040814"; BgMain="#070f26"; SurfDark="#0b1638"; Surf="#11214f"; SurfRaised="#182e6b"; SurfLight="#213e8c"; SurfHover="#2c50b0"
    Pri="#ffd100"; Sec="#3b82f6"; OnPri="#060c1f"; Pr="255, 209, 0"; Sr="59, 130, 246"; Br="7, 15, 38"
  }
  galatasaray = @{
    Name="Galatasaray"; Slug="galatasaray-aslan"; Bg="assets/galatasaray-menu-bg.png"
    BgDark="#140407"; BgMain="#1f080d"; SurfDark="#2b0d14"; Surf="#38121b"; SurfRaised="#4a1925"; SurfLight="#612231"; SurfHover="#782b3d"
    Pri="#fdb912"; Sec="#dc2626"; OnPri="#17070a"; Pr="253, 185, 18"; Sr="220, 38, 38"; Br="31, 8, 13"
  }
  besiktas = @{
    Name="Besiktas Kara Kartal"; Slug="besiktas-kartal"; Bg="assets/besiktas-menu-bg.png"
    BgDark="#060709"; BgMain="#0b0d12"; SurfDark="#12151c"; Surf="#191e26"; SurfRaised="#232934"; SurfLight="#2f3745"; SurfHover="#3c4657"
    Pri="#f4f4f5"; Sec="#e11d48"; OnPri="#0a0c10"; Pr="244, 244, 245"; Sr="225, 29, 72"; Br="11, 13, 18"
  }
  trabzonspor = @{
    Name="Trabzonspor"; Slug="trabzonspor-firtina"; Bg="assets/trabzonspor-menu-bg.png"
    BgDark="#12050f"; BgMain="#1c0918"; SurfDark="#280f23"; Surf="#36152f"; SurfRaised="#471d3e"; SurfLight="#5c2750"; SurfHover="#733264"
    Pri="#38bdf8"; Sec="#e11d48"; OnPri="#0c1420"; Pr="56, 189, 248"; Sr="225, 29, 72"; Br="28, 9, 24"
  }
}

$p = $presets[$Tema]

# Update main-menu.uss wallpaper
$menuPath = Join-Path $dst "main-menu.uss"
$menuText = Get-Content (Join-Path $src "main-menu.uss") -Raw
$menuText = $menuText.Replace('url("assets/hollyman-menu-bg.png")', "url(`"$($p.Bg)`")")
Set-Content -Path $menuPath -Value $menuText -Encoding UTF8 -NoNewline

# Update styles/theme.uss
$theme = (Get-Content (Join-Path $src "styles\theme.uss") -Raw)
$theme = $theme -replace 'Active Variant: .*', "Active Variant: $($p.Name) ($($p.Slug))"
$theme = $theme -replace '--hollyman-primary: #[0-9a-fA-F]+;', "--hollyman-primary: $($p.Pri);"
$theme = $theme -replace '--hollyman-secondary: #[0-9a-fA-F]+;', "--hollyman-secondary: $($p.Sec);"
$theme = $theme -replace '--hollyman-on-primary: #[0-9a-fA-F]+;', "--hollyman-on-primary: $($p.OnPri);"
$theme = $theme -replace '--hollyman-surface-hover: #[0-9a-fA-F]+;', "--hollyman-surface-hover: $($p.SurfHover);"
$theme = $theme -replace '--hollyman-surface-light: #[0-9a-fA-F]+;', "--hollyman-surface-light: $($p.SurfLight);"
$theme = $theme -replace '--hollyman-surface-raised: #[0-9a-fA-F]+;', "--hollyman-surface-raised: $($p.SurfRaised);"
$theme = $theme -replace '--hollyman-surface: #[0-9a-fA-F]+;', "--hollyman-surface: $($p.Surf);"
$theme = $theme -replace '--hollyman-surface-dark: #[0-9a-fA-F]+;', "--hollyman-surface-dark: $($p.SurfDark);"
$theme = $theme -replace '--hollyman-background: #[0-9a-fA-F]+;', "--hollyman-background: $($p.BgMain);"
$theme = $theme -replace '--hollyman-background-dark: #[0-9a-fA-F]+;', "--hollyman-background-dark: $($p.BgDark);"
$theme = $theme -replace 'rgba\(6, 14, 31,', "rgba($($p.Br),"
$theme = $theme -replace 'rgba\(13, 27, 53,', "rgba($($p.Br),"
$theme = $theme -replace 'rgba\(20, 37, 68,', "rgba($($p.Br),"
$theme = $theme -replace 'rgba\(4, 9, 20,', "rgba($($p.Br),"
$theme = $theme -replace 'rgba\(255, 200, 0,', "rgba($($p.Pr),"
$theme = $theme -replace 'rgba\(56, 189, 248,', "rgba($($p.Sr),"
Set-Content -Path (Join-Path $dst "styles\theme.uss") -Value $theme -Encoding UTF8 -NoNewline

Write-Output "Yerel FM27 provasi '$($p.Name)' ($($p.Bg)) olarak hazirlandi -> FM27'de 'Temayi Yeniden Yukle' yapabilirsin!"

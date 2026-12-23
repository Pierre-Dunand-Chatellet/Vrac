# Contrôle Vrac.exe (version, nom, bibliothèques demandées), puis le range avec son LISEZMOI.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Dossier, [string]$Zip)
$ErrorActionPreference = "Stop"

$version = [regex]::Match((Get-Content -Raw Cargo.toml), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw "Version introuvable dans Cargo.toml" }

$infos = (Get-Item $Exe).VersionInfo
if ($infos.ProductName -ne "Vrac" -or $infos.ProductVersion -ne $version) {
  throw "Vrac.exe se dit « $($infos.ProductName) $($infos.ProductVersion) », attendu « Vrac $version »"
}

# Programme sans console : sa sortie ne se lit qu'en la redirigeant.
$sortie = New-TemporaryFile
$p = Start-Process (Resolve-Path $Exe) -ArgumentList "--version" -PassThru -RedirectStandardOutput $sortie
if (-not $p.WaitForExit(15000)) { $p.Kill(); throw "Vrac.exe --version ne répond pas" }
$dit = "$(Get-Content -Raw $sortie)".Trim()
Remove-Item $sortie
if ($dit -ne $version) { throw "Vrac.exe --version répond « $dit », attendu « $version »" }

$texte = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes((Resolve-Path $Exe)))
$manque = [regex]::Matches($texte, '(?i)(vcruntime|msvcp)\d+\w*\.dll') | ForEach-Object Value | Sort-Object -Unique
if ($manque) { throw "Vrac.exe demande une bibliothèque absente de certains PC : $manque" }

New-Item -ItemType Directory -Force $Dossier | Out-Null
Copy-Item $Exe (Join-Path $Dossier "Vrac.exe")
Copy-Item LISEZMOI.txt $Dossier
if ($Zip) { Compress-Archive -Force -Path (Join-Path $Dossier "*") -DestinationPath $Zip }
if ($env:GITHUB_OUTPUT) { "version=$version" | Out-File -Append -Encoding utf8 $env:GITHUB_OUTPUT }
Write-Host "Vrac $version prêt dans $Dossier"

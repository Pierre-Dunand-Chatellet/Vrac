# Fabrique Vrac.msix, le paquet à déposer dans le Microsoft Store (qui le signe lui-même).
# -Avec : fichiers en plus, pour l'essai seulement.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Sortie, [string[]]$Avec = @())
$ErrorActionPreference = "Stop"
$ici = $PSScriptRoot
$version = [regex]::Match((Get-Content -Raw (Join-Path $ici "../Cargo.toml")), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw "Version introuvable dans Cargo.toml" }
$id = Get-Content -Raw (Join-Path $ici "identite.json") | ConvertFrom-Json

$outils = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $outils) { throw "Kit de développement Windows introuvable" }
function Outil([string]$nom) {
  $dit = & (Join-Path $outils.DirectoryName $nom) @args
  if ($LASTEXITCODE) { $dit | Write-Host; throw "$nom a échoué" }
}

$d = Join-Path ([IO.Path]::GetTempPath()) "vrac-paquet-$PID"
New-Item -ItemType Directory $d, "$d/contenu" | Out-Null
$c = "$d/contenu"
Copy-Item $Exe "$c/Vrac.exe"
Copy-Item (Join-Path $ici "../LICENSE") $c
Copy-Item -Recurse (Join-Path $ici "images") $c
foreach ($f in $Avec) { Copy-Item $f $c }

$x = [Security.SecurityElement]
$m = Get-Content -Raw (Join-Path $ici "AppxManifest.xml")
$m = $m.Replace("@NOM@", $x::Escape($id.nom)).Replace("@EDITEUR@", $x::Escape($id.editeur)).Replace("@EDITEUR_AFFICHE@", $x::Escape($id.editeurAffiche)).Replace("@VERSION@", "$version.0")
Set-Content -Encoding utf8NoBOM "$c/AppxManifest.xml" $m

# L'index des images : sans lui, Windows ne trouve pas la bonne taille d'icône.
Outil makepri.exe createconfig /cf "$d/pri.xml" /dq en-US /o
$pri = [xml](Get-Content -Raw "$d/pri.xml")
$pri.resources.RemoveChild($pri.resources.SelectSingleNode("packaging")) | Out-Null
$pri.Save("$d/pri.xml")
Outil makepri.exe new /pr $c /cf "$d/pri.xml" /mn "$c/AppxManifest.xml" /of "$c/resources.pri" /o
New-Item -ItemType Directory -Force (Split-Path ([IO.Path]::GetFullPath($Sortie, $PWD.Path))) | Out-Null
Outil makeappx.exe pack /d $c /p $Sortie /o
Remove-Item -Recurse $d
Write-Host "$Sortie : $($id.nom) $version.0"

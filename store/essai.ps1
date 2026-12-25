# Installe le paquet sur une machine d'essai (jamais sur un vrai PC : le registre et AppData sont modifiés),
# ouvre Vrac, lance un jeu, et vérifie que réglages, pochettes, temps de jeu et sauvegardes vont au bon endroit.
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Mesa, [Parameter(Mandatory)][string]$Captures)
$ErrorActionPreference = "Stop"
$t = $env:RUNNER_TEMP
if (-not $t) { throw "À lancer sur une machine de GitHub seulement" }
New-Item -ItemType Directory -Force $Captures | Out-Null
$script:rates = 0
function Verifie([string]$quoi, [bool]$ok) {
  Write-Host "$(if ($ok) { 'OK   ' } else { 'RATE ' }) $quoi"
  if (-not $ok) { $script:rates++ }
}
function Attends([int]$s, [scriptblock]$test) {
  for ($i = 0; $i -lt $s * 2; $i++) { if (& $test) { return $true }; Start-Sleep -Milliseconds 500 }
  $false
}

# Un jeu qui écrit une sauvegarde, comme un vrai.
$jeu = Join-Path $t "MonJeu\MonJeu.exe"
New-Item -ItemType Directory -Force (Split-Path $jeu) | Out-Null
$code = Join-Path $t "jeu.cs"
@'
using System; using System.IO;
class J { static void Main() {
  foreach (var d in new[] { Environment.SpecialFolder.ApplicationData, Environment.SpecialFolder.LocalApplicationData }) {
    var p = Path.Combine(Environment.GetFolderPath(d), "MonJeuEssai"); Directory.CreateDirectory(p);
    File.WriteAllText(Path.Combine(p, "sauvegarde.txt"), Environment.CurrentDirectory);
  }
  System.Threading.Thread.Sleep(25000);
} }
'@ | Set-Content $code
& "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe "/out:$jeu" $code
if ($LASTEXITCODE) { throw "Le jeu d'essai ne se compile pas" }

# Les réglages de la version en zip, à reprendre.
$zip = Join-Path $env:APPDATA "Vrac"
New-Item -ItemType Directory -Force "$zip\temps" | Out-Null
$il_y_a = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
@{ version_vue = "99.0.0"; langue = 0; page = 0; tab = 3; win = @(1000, 680); custom = @(, @("Mon jeu", $jeu)); last = @{ "other:$jeu" = $il_y_a } } |
  ConvertTo-Json -Depth 6 | Set-Content -Encoding utf8NoBOM "$zip\state.json"
$avant = (Get-FileHash "$zip\state.json").Hash

# Un faux Steam avec un vrai numéro de jeu : sa pochette doit se télécharger.
$steam = Join-Path $t "SteamStore"
New-Item -ItemType Directory -Force "$steam\steamapps\common\Portal", "$steam\config" | Out-Null
'"libraryfolders" { "0" { "path" "' + $steam.Replace("\", "\\") + '" } }' | Set-Content "$steam\steamapps\libraryfolders.vdf"
'"AppState" { "appid" "400" "name" "Portal" "StateFlags" "4" "installdir" "Portal" }' | Set-Content "$steam\steamapps\appmanifest_400.acf"
reg add "HKCU\Software\Valve\Steam" /v SteamPath /t REG_SZ /d $steam /f | Out-Null

# Même paquet que celui du Store, avec un OpenGL logiciel et une signature d'essai.
$msix = Join-Path $t "essai.msix"
& "$PSScriptRoot/paquet.ps1" -Exe $Exe -Sortie $msix -Avec (Get-ChildItem $Mesa -Filter *.dll).FullName
$id = Get-Content -Raw "$PSScriptRoot/identite.json" | ConvertFrom-Json
$cert = New-SelfSignedCertificate -Type Custom -Subject $id.editeur -KeyUsage DigitalSignature -CertStoreLocation Cert:\CurrentUser\My -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
Export-Certificate -Cert $cert -FilePath "$t\essai.cer" | Out-Null
Import-Certificate -FilePath "$t\essai.cer" -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
$signe = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\signtool.exe" | Select-Object -Last 1
& $signe sign /fd SHA256 /sha1 $cert.Thumbprint $msix
if ($LASTEXITCODE) { throw "signature d'essai refusée" }
Add-AppxPackage $msix
$p = Get-AppxPackage $id.nom
Verifie "paquet installé : $($p.PackageFullName)" ([bool]$p)

Add-Type @"
using System; using System.Runtime.InteropServices;
public static class U {
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, int d, UIntPtr e);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr a, int x, int y, int w, int hh, uint f);
}
"@
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
[U]::SetProcessDPIAware() | Out-Null
function Photo([string]$nom) {
  $b = New-Object Drawing.Bitmap 1000, 680; $g = [Drawing.Graphics]::FromImage($b)
  $g.CopyFromScreen(0, 0, 0, 0, $b.Size); $b.Save((Join-Path $Captures $nom)); $g.Dispose(); $b.Dispose()
}
function Clic([int]$x, [int]$y) {
  [U]::SetCursorPos($x - 5, $y) | Out-Null; Start-Sleep -Milliseconds 200; [U]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 300
  [U]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80; [U]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
}
# Le même appel que le menu Démarrer, mais qui rend le numéro du programme ou l'erreur de Windows.
[Environment]::SetEnvironmentVariable("GALLIUM_DRIVER", "llvmpipe", "User")
Add-Type @"
using System; using System.Runtime.InteropServices;
[ComImport, Guid("2e941141-7f97-4756-ba1d-9decde894a3d"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface IActive { [PreserveSig] int ActivateApplication([MarshalAs(UnmanagedType.LPWStr)] string id, [MarshalAs(UnmanagedType.LPWStr)] string args, int options, out uint pid); }
[ComImport, Guid("45BA127D-10A8-46EA-8AB7-56EA9078943C")] class Active {}
public static class Lance { public static string App(string id) { uint pid; int r = ((IActive)new Active()).ActivateApplication(id, null, 0, out pid); return "resultat 0x" + r.ToString("x8") + ", programme " + pid; } }
"@
$depart = Get-Date
Write-Host "       $([Lance]::App("$($p.PackageFamilyName)!Vrac"))"
$ouvert = Attends 45 { $script:v = Get-Process Vrac -ErrorAction SilentlyContinue | Where-Object MainWindowTitle -eq "Vrac" | Select-Object -First 1; [bool]$script:v }
Verifie "Vrac s'ouvre depuis le menu Démarrer" $ouvert
if (-not $ouvert) {
  Get-Process Vrac -ErrorAction SilentlyContinue | Format-List Id, Path, MainWindowTitle, SessionId | Out-String | Write-Host
  foreach ($j in "Application", "Microsoft-Windows-AppModel-Runtime/Admin", "Microsoft-Windows-TWinUI/Operational") {
    Get-WinEvent -FilterHashtable @{ LogName = $j; StartTime = $depart } -ErrorAction SilentlyContinue | Select-Object -First 8 | ForEach-Object { Write-Host "[$j] $($_.Id) $($_.Message)" }
  }
  Photo "store-echec.png"
  exit 1
}
Verifie "il vient bien du paquet : $($v.Path)" $v.Path.StartsWith($p.InstallLocation, "OrdinalIgnoreCase")
[U]::SetWindowPos($v.MainWindowHandle, [IntPtr](-1), 0, 0, 0, 0, 0x0001) | Out-Null
[U]::SetForegroundWindow($v.MainWindowHandle) | Out-Null

$base = Join-Path $env:LOCALAPPDATA "Packages\$($p.PackageFamilyName)"
Verifie "réglages du zip repris" (Attends 5 { (Get-Content -Raw "$base\LocalState\Vrac\state.json" -ErrorAction SilentlyContinue) -match "MonJeu" })
Verifie "pochette de Steam téléchargée" (Attends 25 { [bool](Get-ChildItem "$base\LocalCache\Vrac\covers" -ErrorAction SilentlyContinue | Where-Object { $_.Length -gt 1000 -and $_.Extension -ne ".tmp" }) })
Get-ChildItem -Recurse $base -File | ForEach-Object { Write-Host "       $($_.FullName.Substring($base.Length)) $($_.Length)" }
Photo "store-jeux.png"

Clic 107 375
$reel = "$env:APPDATA\MonJeuEssai\sauvegarde.txt", "$env:LOCALAPPDATA\MonJeuEssai\sauvegarde.txt"
Verifie "le jeu s'ouvre et sauvegarde dans le vrai AppData" (Attends 15 { (Test-Path $reel[0]) -and (Test-Path $reel[1]) })
$detourne = Get-ChildItem -Recurse $base -Filter sauvegarde.txt -ErrorAction SilentlyContinue
Verifie "aucune sauvegarde détournée dans le paquet $($detourne.FullName)" (-not $detourne)
if (Test-Path $reel[0]) { Verifie "le jeu part de son dossier" ((Get-Content $reel[0]) -eq (Split-Path $jeu)) }
Start-Sleep 1
Photo "store-lancement.png"
Verifie "temps de jeu compté" (Attends 60 { [bool](Get-ChildItem "$base\LocalState\Vrac\temps\*.json" -ErrorAction SilentlyContinue) })
Get-Content "$base\LocalState\Vrac\temps\*.json" -ErrorAction SilentlyContinue | Write-Host

Clic 137 38; Start-Sleep 3; Photo "store-reglages.png"
Verifie "Vrac tourne toujours" (-not $v.HasExited)
Verifie "réglages de la version en zip intacts" ((Get-FileHash "$zip\state.json").Hash -eq $avant)
Get-Process Vrac -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$($p.InstallLocation)*" } | Stop-Process
Remove-AppxPackage $p.PackageFullName
Verifie "désinstallé sans rien laisser" (Attends 15 { -not (Test-Path "$base\LocalState\Vrac") })
if ($rates) { Write-Host "$rates vérification(s) ratée(s)"; exit 1 }

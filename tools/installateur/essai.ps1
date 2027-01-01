<#
.SYNOPSIS
  Essaie l'installateur de bout en bout : installation, lancement, mise à jour, désinstallation.
  -Ancien : installateur de la dernière version publiée, point de départ de la mise à jour.
.DESCRIPTION
  Installe réellement VECTOR et efface ses données : réservé à une machine jetable, comme un exécuteur GitHub.
#>
param([Parameter(Mandatory)][string]$Setup, [string]$Captures, [string]$Ancien)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Cet essai modifie la session Windows : il ne tourne que sur un exécuteur GitHub.' }

$app = Join-Path $env:LOCALAPPDATA 'Programs\VECTOR'
$data = Join-Path $env:LOCALAPPDATA 'VECTOR'
$exe = Join-Path $app 'VECTOR.exe'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\VECTOR'
$links = (Join-Path ([Environment]::GetFolderPath('Desktop')) 'VECTOR.lnk'), (Join-Path ([Environment]::GetFolderPath('Programs')) 'VECTOR.lnk')

function Assert([bool]$Ok, [string]$What) {
    if (-not $Ok) { throw "ÉCHEC : $What" }
    Write-Host "ok   $What"
}
function Wait-Until([scriptblock]$Test, [int]$Seconds = 30) {
    $end = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Test)) { if ((Get-Date) -gt $end) { return $false }; Start-Sleep -Milliseconds 250 }
    $true
}
function Install([string[]]$More = @(), [string]$File = $Setup) {
    $p = Start-Process $File -ArgumentList (@('/S') + $More) -PassThru
    if (-not $p.WaitForExit(180000)) { throw 'Installateur bloqué' }
    Assert ($p.ExitCode -eq 0) "installateur terminé, code $($p.ExitCode)"
}
# Installe en cliquant « Suivant » à chaque page, comme une personne. Renvoie tous les textes affichés.
function Install-Visible {
    Add-Type -Namespace Essai -Name Fenetre -MemberDefinition @'
public delegate bool Rappel(IntPtr w, IntPtr p);
[DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr w, Rappel r, IntPtr p);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr w, System.Text.StringBuilder s, int n);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
[DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr w);
[DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr w, int id);
[DllImport("user32.dll")] public static extern bool PostMessage(IntPtr w, uint m, IntPtr a, IntPtr b);
public static string[] Textes(IntPtr w) {
    var o = new System.Collections.Generic.List<string>();
    EnumChildWindows(w, (c, p) => {
        var s = new System.Text.StringBuilder(1024);
        if (IsWindowVisible(c) && GetWindowText(c, s, 1024) > 0) o.Add(s.ToString());
        return true;
    }, IntPtr.Zero);
    return o.ToArray();
}
'@
    $p = Start-Process $Setup -PassThru
    $null = $p.Handle
    $seen = [System.Collections.Generic.List[string]]::new()
    $done = Wait-Until {
        $p.Refresh()
        if ($p.HasExited) { return $true }
        $w = $p.MainWindowHandle
        if ($w -ne 0) {
            [Essai.Fenetre]::Textes($w) | Where-Object { $_ -notin $seen } | ForEach-Object { $seen.Add($_) }
            $next = [Essai.Fenetre]::GetDlgItem($w, 1) # Suivant, Installer, puis Fermer
            if ($next -ne 0 -and [Essai.Fenetre]::IsWindowEnabled($next)) { $null = [Essai.Fenetre]::PostMessage($w, 0x111, [IntPtr]1, $next) }
            Start-Sleep -Milliseconds 750
        }
        $false
    } 180
    if (-not $done) { $p.Kill(); throw "Installateur bloqué. Textes affichés : $($seen -join ' | ')" }
    Assert ($p.ExitCode -eq 0) "installateur terminé page par page, code $($p.ExitCode)"
    $seen
}
function Uninstall([string[]]$More = @()) {
    Start-Process (Join-Path $app 'uninstall.exe') -ArgumentList (@('/S') + $More) -Wait
    Assert (Wait-Until { -not (Test-Path $exe) -and -not (Test-Path $key) }) 'programme et entrée de désinstallation retirés'
    Assert (Wait-Until { -not ($links | Where-Object { Test-Path $_ }) }) 'raccourcis retirés'
}
function Get-Print { (Get-ChildItem $data -Recurse -File | Where-Object { $_.FullName -notlike '*\webview\*' } | Get-FileHash | ForEach-Object { "$($_.Path)=$($_.Hash)" }) -join "`n" }

# Des données existent déjà, comme chez quelqu'un qui utilisait l'archive.
New-Item -ItemType Directory -Force (Join-Path $data 'profils') | Out-Null
$sample = Get-Content (Join-Path $PSScriptRoot '..\..\exemples\profil-hybrid-50.json') -Raw -Encoding utf8 | ConvertFrom-Json
$sample.id = 'temoin'; $sample.name = 'Témoin'; $sample.builtin = $false
[IO.File]::WriteAllText((Join-Path $data 'profils\temoin.json'), ($sample | ConvertTo-Json -Depth 20))

Write-Host '--- Première installation'
$before = Get-Print
Install
Assert (Test-Path $exe) 'programme installé hors du dossier des données'
Assert ((Test-Path (Join-Path $app 'vector-verify.exe')) -and (Test-Path (Join-Path $app 'LICENCES-TIERS.txt'))) 'outil de contrôle et licences présents'
Assert (-not ($links | Where-Object { -not (Test-Path $_) })) 'raccourcis du bureau et du menu Démarrer'
Assert ((Get-ItemProperty $key).DisplayVersion -eq (Get-Item $exe).VersionInfo.ProductVersion) "version $((Get-ItemProperty $key).DisplayVersion) annoncée à Windows"
Assert ((Get-Print) -eq $before) 'données existantes intactes'
& (Join-Path $app 'vector-verify.exe') liste | Out-Null
Assert ($LASTEXITCODE -eq 0) 'vector-verify démarre'

Write-Host '--- Parcours complet dans le programme installé'
# L'exécuteur est administrateur, et WebView2 ignore alors les variables d'environnement. Seule une stratégie
# machine ouvre encore le port de débogage dont le parcours a besoin.
$policy = 'HKLM:\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments'
New-Item -Force $policy | Out-Null
Set-ItemProperty $policy -Name 'VECTOR.exe' -Value '--remote-debugging-port=9333'
$env:VECTOR_PORT = '9333'
& node (Join-Path $PSScriptRoot '..\..\ui\e2e\run.mjs') $exe $Captures
if ($LASTEXITCODE -ne 0) {
    # De quoi comprendre sans relancer : processus, fenêtres et écran.
    Get-CimInstance Win32_Process | Where-Object { $_.Name -in 'VECTOR.exe', 'msedgewebview2.exe' } | Format-List ProcessId, ParentProcessId, Name, CommandLine | Out-String -Width 400 | Write-Host
    Get-Process | Where-Object MainWindowTitle | Format-Table Id, ProcessName, MainWindowTitle | Out-String | Write-Host
    Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 2; StartTime = (Get-Date).AddMinutes(-5) } -ErrorAction SilentlyContinue | Select-Object -First 5 | Format-List ProviderName, Message | Out-String | Write-Host
    if ($Captures) {
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $image = [System.Drawing.Bitmap]::new($b.Width, $b.Height)
        [System.Drawing.Graphics]::FromImage($image).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
        New-Item -ItemType Directory -Force $Captures | Out-Null
        $image.Save((Join-Path $Captures 'echec-ecran.png'))
    }
    throw 'ÉCHEC : parcours complet'
}
Write-Host 'ok   parcours complet'

Remove-Item $policy -Recurse

$new = (Get-ItemProperty $key).DisplayVersion
if ($Ancien) {
    Write-Host '--- Retour à la dernière version publiée'
    Uninstall
    Install -File $Ancien
    $old = (Get-ItemProperty $key).DisplayVersion
    Write-Host "     départ : $old, arrivée : $new"
}
Write-Host '--- Mise à jour, VECTOR ouvert'
$p = Start-Process $exe -PassThru
$null = $p.Handle # sans cette lecture, le code de sortie serait perdu
Assert (Wait-Until { $p.Refresh(); $p.MainWindowHandle -ne 0 }) 'fenêtre ouverte'
Start-Sleep 5
Assert (-not $p.HasExited) 'VECTOR reste ouvert'
$before = Get-Print
Install
Assert ($p.HasExited) 'ancienne version fermée'
Assert ($p.ExitCode -eq 0) "fermeture normale et non forcée, code $($p.ExitCode)"
Assert ((Get-Print) -eq $before) 'données conservées après la mise à jour'
Assert ((Get-ItemProperty $key).DisplayVersion -eq $new -and (Get-Item $exe).VersionInfo.ProductVersion -eq $new) "version $new en place"
$p = Start-Process $exe -PassThru
Assert (Wait-Until { $p.Refresh(); $p.MainWindowHandle -ne 0 }) 'nouvelle version ouverte avec les données existantes'
Start-Sleep 3
$null = $p.CloseMainWindow()
Assert ($p.WaitForExit(15000)) 'nouvelle version refermée'
Assert (-not (Get-ChildItem $data -Recurse -File | Where-Object Name -Match 'illisible|ecarte')) 'aucune donnée écartée'

if ($Ancien -and $old -ne $new) { # relancé après la publication, l'essai partirait de la même version
    Write-Host '--- Mise à jour avec les options de VECTOR (commands.rs), VECTOR encore ouvert'
    Uninstall
    Install -File $Ancien
    $v = Start-Process $exe -PassThru
    $null = $v.Handle
    Assert (Wait-Until { $v.Refresh(); $v.MainWindowHandle -ne 0 }) 'ancienne version ouverte'
    Start-Sleep 5
    $before = Get-Print
    $p = Start-Process $Setup -ArgumentList '/P', '/UPDATE', '/R' -PassThru
    $null = $p.Handle
    Assert ($p.WaitForExit(180000)) 'terminée sans aucune question'
    Assert ($v.HasExited -and $v.ExitCode -eq 0) "ancienne version fermée normalement, code $($v.ExitCode)"
    Assert ($p.ExitCode -eq 0) "installateur terminé, code $($p.ExitCode)"
    Assert ((Get-ItemProperty $key).DisplayVersion -eq $new -and (Get-Item $exe).VersionInfo.ProductVersion -eq $new) "version $new en place"
    Assert (-not ($links | Where-Object { -not (Test-Path $_) })) 'raccourcis gardés'
    Assert (Wait-Until { Get-Process VECTOR -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } }) 'VECTOR relancé seul'
    Start-Sleep 3
    Get-Process VECTOR | ForEach-Object { $null = $_.CloseMainWindow() }
    Assert (Wait-Until { -not (Get-Process VECTOR -ErrorAction SilentlyContinue) }) 'VECTOR refermé'
    Assert ((Get-Print) -eq $before) 'données conservées'

    Write-Host '--- Mise à jour page par page'
    Uninstall
    Install -File $Ancien
    $before = Get-Print
    $texts = Install-Visible
    $texts | ForEach-Object { Write-Host "     | $_" }
    Assert ([bool]($texts -match 'VECTOR')) 'pages affichées'
    Assert (-not ($texts -match 'désinstaller')) 'aucune page ne propose de désinstaller pour mettre à jour'
    Assert (-not ($texts -match 'dossier d.installation|Parcourir')) 'le dossier déjà choisi est gardé'
    Assert ((Get-ItemProperty $key).DisplayVersion -eq $new) "version $new en place"
    # La dernière page lance VECTOR.
    Assert (Wait-Until { Get-Process VECTOR -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } }) 'VECTOR lancé à la fin'
    Start-Sleep 3
    Get-Process VECTOR | ForEach-Object { $null = $_.CloseMainWindow() }
    Assert (Wait-Until { -not (Get-Process VECTOR -ErrorAction SilentlyContinue) }) 'VECTOR refermé'
    Assert ((Get-Print) -eq $before) 'données conservées'
}
Write-Host '--- Désinstallation'
Uninstall
Assert (Test-Path (Join-Path $data 'profils\temoin.json')) 'données conservées par défaut'
Install
Uninstall '/DELETEAPPDATA'
Assert (Wait-Until { -not (Test-Path $data) }) 'données supprimées quand on le demande'
Write-Host 'Installateur : tout est réussi.'

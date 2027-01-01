<#
.SYNOPSIS
  Essaie l'installateur de bout en bout : installation, lancement, mise à jour, désinstallation.
.DESCRIPTION
  Installe réellement VECTOR et efface ses données : réservé à une machine jetable, comme un exécuteur GitHub.
#>
param([Parameter(Mandatory)][string]$Setup, [string]$Captures)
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
function Install([string[]]$More = @()) {
    $p = Start-Process $Setup -ArgumentList (@('/S') + $More) -PassThru
    if (-not $p.WaitForExit(180000)) { throw 'Installateur bloqué' }
    Assert ($p.ExitCode -eq 0) "installateur terminé, code $($p.ExitCode)"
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
& node (Join-Path $PSScriptRoot '..\..\ui\e2e\run.mjs') $exe $Captures
Assert ($LASTEXITCODE -eq 0) 'parcours complet'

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

Write-Host '--- Désinstallation'
Uninstall
Assert (Test-Path (Join-Path $data 'profils\temoin.json')) 'données conservées par défaut'
Install
Uninstall '/DELETEAPPDATA'
Assert (Wait-Until { -not (Test-Path $data) }) 'données supprimées quand on le demande'
Write-Host 'Installateur : tout est réussi.'

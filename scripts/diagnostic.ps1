<#
.SYNOPSIS
  Affiche l'état du système utile à VECTOR. Lecture seule : rien n'est modifié ni envoyé.
.DESCRIPTION
  Les identifiants d'instance, qui sont uniques à chaque machine, ne sont pas affichés.
#>
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
function Get-ServiceText([string]$Name) {
    $s = Get-Service -Name $Name -ErrorAction SilentlyContinue
    if ($s) { "présent, $($s.Status)" } else { 'absent' }
}

Write-Host '--- Système'
$os = Get-CimInstance Win32_OperatingSystem
"Windows        : $($os.Caption) ($($os.Version))"
"Processeur     : $((Get-CimInstance Win32_Processor | Select-Object -First 1).Name)"
$wv = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}',
      'HKCU:\Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}' |
    Where-Object { Test-Path $_ } | ForEach-Object { (Get-ItemProperty $_).pv } | Select-Object -First 1
"WebView2       : $(if ($wv) { $wv } else { 'absent, VECTOR ne peut pas démarrer' })"

Write-Host '--- Sortie vers les jeux'
"ViGEmBus       : $(Get-ServiceText 'ViGEmBus')"
"HidHide        : $(Get-ServiceText 'HidHide')"

Write-Host '--- Manettes et périphériques Razer branchés'
Get-CimInstance Win32_PnPEntity |
    Where-Object { $_.PNPDeviceID -match 'VID_1532|IG_\d\d|VID_045E&PID_028E' -and $_.Present } |
    ForEach-Object {
        $id = [regex]::Match($_.PNPDeviceID, 'VID_[0-9A-F]{4}&PID_[0-9A-F]{4}(&MI_\d\d)?(&IG_\d\d)?').Value
        '{0,-34} {1}' -f $id, $_.Name
    } | Sort-Object -Unique

Write-Host '--- Programmes pouvant créer ou lire une manette'
$found = Get-Process | Where-Object { $_.ProcessName -match '^(steam|DS4Windows|reWASD.*|Nebula.*|RazerAppEngine|vector|RocketLeague)$' } |
    Select-Object -ExpandProperty ProcessName -Unique
if ($found) { $found } else { 'aucun repéré' }

$v = @((Join-Path $env:LOCALAPPDATA 'Programs\VECTOR\vector-verify.exe'), (Join-Path $root 'tools\vector-verify\target\release\vector-verify.exe')) |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if ($v) { Write-Host '--- Lecture indépendante (vector-verify liste)'; & $v liste }
exit 0

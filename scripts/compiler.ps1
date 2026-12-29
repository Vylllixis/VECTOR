<#
.SYNOPSIS
  Compile VECTOR et vector-verify, puis assemble la version portable dans dist\VECTOR.
.DESCRIPTION
  N'installe rien et ne modifie aucun réglage Windows. Utilise la chaîne locale .tools si elle
  existe, sinon les commandes cargo, node et npm du PATH. Voir README.md pour les prérequis.
.PARAMETER SansTests
  Saute les tests et l'analyse statique.
#>
param([switch]$SansTests)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$tools = Join-Path $root '.tools'

function Invoke-Step([string]$Name, [string]$Dir, [string]$Exe, [string[]]$Arguments) {
    Write-Host "== $Name"
    Push-Location $Dir
    try {
        # cmd /c évite que PowerShell 5.1 prenne la progression écrite sur stderr pour une erreur.
        & cmd.exe /d /c "$Exe $($Arguments -join ' ') 2>&1"
        if ($LASTEXITCODE -ne 0) { throw "$Name : échec (code $LASTEXITCODE)" }
    } finally { Pop-Location }
}

if (Test-Path (Join-Path $tools 'rust\bin\cargo.exe')) {
    $env:PATH = "$tools\rust\bin;$tools\node;$tools\w64devkit\bin;$env:PATH"
    $env:CARGO_HOME = "$tools\cargo-home"
    $env:npm_config_cache = "$tools\npm-cache"
    $env:LIBRARY_PATH = "$tools\lib"
    New-Item -ItemType Directory -Force "$tools\tmp" | Out-Null
    $env:TMP = "$tools\tmp"; $env:TEMP = "$tools\tmp"
}
foreach ($c in 'cargo', 'node', 'npm') {
    if (-not (Get-Command $c -ErrorAction SilentlyContinue)) { throw "$c est introuvable. Voir les prérequis de README.md." }
}
if (Get-Process -Name vector -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$root\*" }) {
    throw 'VECTOR est ouvert depuis ce dossier. Fermez-le avant de compiler.'
}

# Les chemins personnels ne doivent pas rester dans les exécutables.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$root=vector", "--remap-path-prefix=$cargoHome=cargo") -join [char]0x1f

$ui = Join-Path $root 'ui'
$verify = Join-Path $root 'tools\vector-verify'
Invoke-Step 'Dépendances de l''interface' $ui 'npm' @('ci', '--no-audit', '--no-fund')
if (-not $SansTests) {
    Invoke-Step 'Contrôle TypeScript et Svelte' $ui 'npm' @('run', 'check')
    Invoke-Step 'Tests de l''interface' $ui 'npm' @('test')
}
Invoke-Step 'Interface' $ui 'npm' @('run', 'build')
if (-not $SansTests) {
    Invoke-Step 'Tests du moteur' $root 'cargo' @('test', '--workspace', '--locked')
    Invoke-Step 'Tests de vector-verify' $verify 'cargo' @('test', '--locked')
}
Invoke-Step 'Application' $root 'cargo' @('build', '--release', '--locked', '-p', 'vector')
Invoke-Step 'vector-verify' $verify 'cargo' @('build', '--release', '--locked')

$out = Join-Path $root 'dist\VECTOR'
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item (Join-Path $root 'target\release\vector.exe') (Join-Path $out 'VECTOR.exe') -Force
$loader = Join-Path $root 'target\release\WebView2Loader.dll'
if (Test-Path $loader) { Copy-Item $loader $out -Force } # absent avec la chaîne MSVC, qui lie ce composant statiquement
Copy-Item (Join-Path $verify 'target\release\vector-verify.exe') $out -Force
Copy-Item (Join-Path $root 'docs\LICENCES-TIERS.txt') $out -Force
Copy-Item (Join-Path $root 'docs\SORTIE.md') $out -Force
Write-Host "Version portable : $out"

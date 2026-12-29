<#
.SYNOPSIS
  Lance VECTOR en lecture seule.
.PARAMETER Portable
  Conserve profils et réglages à côté de l'exécutable au lieu de %LOCALAPPDATA%\VECTOR.
#>
param([switch]$Portable)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$exe = @('dist\VECTOR\VECTOR.exe', 'VECTOR\VECTOR.exe', 'portable\VECTOR.exe') |
    ForEach-Object { Join-Path $root $_ } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $exe) { throw 'VECTOR.exe est introuvable. Lancez d''abord scripts\compiler.ps1.' }
if ($Portable) { New-Item -ItemType Directory -Force (Join-Path (Split-Path $exe) 'data') | Out-Null }
Start-Process $exe

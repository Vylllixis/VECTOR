<#
.SYNOPSIS
  Assemble l'archive privée dist\VECTOR-<version>.zip. Rien n'est envoyé.
.DESCRIPTION
  Copie une liste fermée de fichiers, cherche les chemins personnels, puis compresse.
#>
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $root 'dist'
$version = [regex]::Match((Get-Content (Join-Path $root 'Cargo.toml') -Raw), '(?m)^version = "([^"]+)"').Groups[1].Value
$name = "VECTOR-$version"
$stage = Join-Path $dist $name
$zip = Join-Path $dist "$name.zip"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force -Confirm:$false }
New-Item -ItemType Directory -Force $stage | Out-Null

$files = 'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.gitignore', 'README.md', 'CLAUDE.md', 'TEST_REPORT.md', 'QUESTIONS.md', 'PROGRESS.md'
foreach ($f in $files) { Copy-Item (Join-Path $root $f) $stage }
$skip = 'target', 'node_modules', 'dist', 'gen', 'data', '.git', '.tools'
foreach ($d in 'crates', 'src-tauri', 'ui', 'tools', 'docs', 'scripts', 'exemples') {
    $base = Join-Path $root $d
    $queue = New-Object System.Collections.Queue
    $queue.Enqueue($base)
    while ($queue.Count) {
        $dir = $queue.Dequeue()
        $target = Join-Path $stage $dir.Substring($root.Length + 1)
        New-Item -ItemType Directory -Force $target | Out-Null
        foreach ($i in Get-ChildItem -LiteralPath $dir -Force) {
            if ($i.Attributes -band [IO.FileAttributes]::ReparsePoint) { continue }
            if ($i.PSIsContainer) { if ($skip -notcontains $i.Name) { $queue.Enqueue($i.FullName) } }
            elseif ($i.Extension -ne '.log') { Copy-Item -LiteralPath $i.FullName $target }
        }
    }
}
$portable = Join-Path $dist 'VECTOR'
if (Test-Path (Join-Path $portable 'VECTOR.exe')) {
    New-Item -ItemType Directory -Force (Join-Path $stage 'portable') | Out-Null
    # Fichiers de premier niveau seulement : un dossier data contiendrait des profils privés.
    Get-ChildItem $portable -File | Copy-Item -Destination (Join-Path $stage 'portable')
} else { Write-Warning 'Version portable absente : archive de sources uniquement.' }

# Refuse d'archiver un chemin personnel, y compris dans les exécutables.
$needles = @($env:USERPROFILE, $env:USERPROFILE.Replace('\', '/'), $env:USERPROFILE.Replace('\', '\\'), ($env:USERPROFILE -replace '[^A-Za-z0-9]', '_'))
$latin1 = [Text.Encoding]::GetEncoding(28591)
$bad = foreach ($f in Get-ChildItem $stage -Recurse -File) {
    $bytes = [IO.File]::ReadAllBytes($f.FullName)
    $text = $latin1.GetString($bytes)
    $wide = [Text.Encoding]::Unicode.GetString($bytes)
    foreach ($n in $needles) {
        if ($text.IndexOf($n, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or $wide.IndexOf($n, [StringComparison]::OrdinalIgnoreCase) -ge 0) { $f.FullName; break }
    }
}
if ($bad) { throw "Chemin personnel trouvé dans :`n$($bad -join "`n")" }

if (Test-Path $zip) { Remove-Item $zip -Confirm:$false }
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$archive = [IO.Compression.ZipFile]::Open($zip, 'Create')
try {
    foreach ($f in Get-ChildItem $stage -Recurse -File -Force) {
        # Barres obliques imposées par le format ZIP ; .NET Framework écrirait sinon des barres inverses.
        $entry = $f.FullName.Substring($dist.Length + 1).Replace('\', '/')
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $f.FullName, $entry, 'Optimal') | Out-Null
    }
} finally { $archive.Dispose() }
Remove-Item $stage -Recurse -Force -Confirm:$false
"Archive : $zip ($([math]::Round((Get-Item $zip).Length / 1MB, 1)) Mo)"
"SHA-256 : $((Get-FileHash $zip -Algorithm SHA256).Hash)"

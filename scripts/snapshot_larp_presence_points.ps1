param(
  [string]$LarpSource = 'D:\Users\hybrid2391\Tools\larp-1.3.0',
  [string]$OutDir = (Join-Path $PSScriptRoot '..\patch')
)
$ErrorActionPreference = 'Stop'
$files = @(
  'crates/larp-hle/src/modules/xgameruntime.rs',
  'crates/larp-hle/src/modules/xuser.rs',
  'crates/larp-hle/src/modules/xgame.rs',
  'crates/larp-hle/src/modules/mod.rs'
)
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$manifest = @()
foreach ($rel in $files) {
  $src = Join-Path $LarpSource $rel
  if (!(Test-Path -LiteralPath $src)) { throw "Missing: $src" }
  $dst = Join-Path $OutDir ($rel -replace '[\\/:]','__')
  Copy-Item -LiteralPath $src -Destination $dst -Force
  $sha = [System.BitConverter]::ToString([System.Security.Cryptography.SHA256]::Create().ComputeHash([System.IO.File]::ReadAllBytes($src))).Replace('-','').ToLowerInvariant()
  $manifest += [ordered]@{ relative = $rel; source = $src; snapshot = $dst; sha256 = $sha }
}
$manifest | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath (Join-Path $OutDir 'manifest.json') -Encoding UTF8
Write-Output "Snapshot created: $OutDir"

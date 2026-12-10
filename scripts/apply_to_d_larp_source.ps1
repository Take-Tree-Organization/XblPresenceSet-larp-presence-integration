param(
  [string]$LarpSource = 'D:\Users\hybrid2391\Tools\larp-1.3.0',
  [string]$Impl = 'C:\Users\hybrid2391\Desktop\larp-presence-integration\impl'
)
$ErrorActionPreference='Stop'
$map = @{
  'crates__larp-hle__src__modules__presence.rs' = 'crates/larp-hle/src/modules/presence.rs'
  'crates__larp-hle__src__modules__mod.rs'      = 'crates/larp-hle/src/modules/mod.rs'
}
foreach($k in $map.Keys){
  $src = Join-Path $Impl ("crates\larp-hle\src\modules\" + ($k -replace '^crates__larp-hle__src__modules__',''))
  $dst = Join-Path $LarpSource $map[$k]
  Copy-Item -LiteralPath $src -Destination $dst -Force
  Write-Output "APPLIED: $($map[$k])"
}
Write-Output "Applied to D: source now contains staged presence bridge files. Build with cargo on Windows target as usual."

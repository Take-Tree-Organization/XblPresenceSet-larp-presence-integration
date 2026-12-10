param(
  [string]$LarpSource = 'D:\Users\hybrid2391\Tools\larp-1.3.0'
)
$ErrorActionPreference = 'Stop'
$checks = @(
  @{ Name='xgameruntime has presence area'; Path='crates/larp-hle/src/modules/xgameruntime.rs'; Pattern='presence' },
  @{ Name='xuser has Xbl presence'; Path='crates/larp-hle/src/modules/xuser.rs'; Pattern='XblPresence|presence' },
  @{ Name='xgame has rich presence'; Path='crates/larp-hle/src/modules/xgame.rs'; Pattern='RichPresence|presence' }
)
$found = $false
foreach ($c in $checks) {
  $p = Join-Path $LarpSource $c.Path
  if (!(Test-Path -LiteralPath $p)) { Write-Output "MISSING $($c.Path)"; continue }
  $hit = Select-String -LiteralPath $p -Pattern $c.Pattern -AllMatches -ErrorAction SilentlyContinue
  if ($hit) { $found = $true; Write-Output "FOUND: $($c.Name) ($(@($hit).Count) matches)" }
  else { Write-Output "NOT FOUND: $($c.Name)" }
}
if (-not $found) { Write-Output 'Status: no presence hook detected in larp source (expected for 1.3.0).' }

# Run larp and capture logs to inspect real presence calls/states (no source changes by this script)
param(
  [string]$LarpExe = 'D:\Users\hybrid2391\Games\Grand Theft Auto VI\larp.exe',
  [string]$LogDir = 'C:\Users\hybrid2391\Desktop\larp-presence-integration\logs'
)
$ErrorActionPreference='Stop'
New-Item -ItemType Directory -Force -Path $LogDir | Out-Null
$stamp = Get-Date -Format 'yyyyMMdd-HHmmss'
$log = Join-Path $LogDir "larp-run-$stamp.log"
$env:RUST_LOG = if ($env:RUST_LOG) { $env:RUST_LOG } else { 'info,presence=trace,larp_hle=info' }
Write-Output "Logging to $log"
& $LarpExe *>&1 | Tee-Object -FilePath $log

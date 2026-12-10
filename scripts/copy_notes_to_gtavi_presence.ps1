param([string]$Dest = 'C:\Users\hybrid2391\Desktop\GTAVI-PRESENCE-main')
$src = 'C:\Users\hybrid2391\Desktop\larp-presence-integration'
Copy-Item -LiteralPath (Join-Path $src 'README.md') -Destination (Join-Path $Dest 'LARP_SOURCE_INTEGRATION_NOTES.md') -Force
Copy-Item -LiteralPath (Join-Path $src 'scripts\check_presence_hooks.ps1') -Destination (Join-Path $Dest 'check_larp_presence_hooks.ps1') -Force
Copy-Item -LiteralPath (Join-Path $src 'scripts\snapshot_larp_presence_points.ps1') -Destination (Join-Path $Dest 'snapshot_larp_presence_points.ps1') -Force
Write-Output 'copied'

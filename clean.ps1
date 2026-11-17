#Requires -Version 7
<#
Limpeza: apaga target\ (build do cargo) e dist\.stage\. Com -Dist apaga tambem dist\ (todos os produtos).
#>
param([switch]$Dist)
$ErrorActionPreference = "Stop"
$paths = @("target", "dist\.stage")
if ($Dist) { $paths += "dist" }
foreach ($p in $paths) {
    $full = Join-Path $PSScriptRoot $p
    if (Test-Path $full) {
        Remove-Item -Recurse -Force $full
        Write-Host "apagado: $p"
    }
}

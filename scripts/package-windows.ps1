param([Parameter(Mandatory = $true)][string]$Version)
$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Invalid release version: $Version" }
if (-not (Test-Path 'target/release/focustime.exe')) { throw 'Missing release executable' }

$stage = Join-Path ([System.IO.Path]::GetTempPath()) ([System.IO.Path]::GetRandomFileName())
$package = "dist/focustime-v$Version-windows-x86_64.zip"
New-Item -ItemType Directory -Force -Path $stage, 'dist' | Out-Null
try {
    Copy-Item 'target/release/focustime.exe', 'assets/logo/logo-icon.ico', 'LICENSE' -Destination $stage
    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $package -Force
    if ((Get-Item $package).Length -eq 0) { throw 'Empty Windows package' }
    Write-Output $package
} finally {
    Remove-Item $stage -Recurse -Force
}

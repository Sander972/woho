# Builds the stable Windows installer and copies it to dist/ under the asset names the auto-updater looks up on GitHub releases (see github_asset_name in crates/auto_update/src/auto_update.rs).
$start = Get-Date
pwsh -NoProfile -ExecutionPolicy Bypass -File "$PSScriptRoot\build-stable.ps1" @args
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$dist = Join-Path $PSScriptRoot "dist"
New-Item -ItemType Directory -Path $dist -Force | Out-Null

# build-stable.ps1 names the installer Woho-<arch>-stable-<version>.exe; the updater wants Woho-<arch>.exe.
Get-ChildItem "$PSScriptRoot\target\Woho-*-stable-*.exe" | Where-Object { $_.LastWriteTime -ge $start } | ForEach-Object {
    $assetName = ($_.Name -replace '-stable-.+\.exe$', '.exe')
    Copy-Item -Path $_.FullName -Destination (Join-Path $dist $assetName) -Force
    Write-Output "dist\$assetName"
}
# Only present when built with -RemoteServer; already named as the updater expects.
Get-ChildItem "$PSScriptRoot\target\woho-remote-server-windows-*.gz" -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -ge $start } | ForEach-Object {
    Copy-Item -Path $_.FullName -Destination (Join-Path $dist $_.Name) -Force
    Write-Output "dist\$($_.Name)"
}

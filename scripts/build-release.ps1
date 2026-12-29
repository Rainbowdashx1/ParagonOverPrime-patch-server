param(
    [string]$Version = "local",
    [string]$OutputDirectory = "dist"
)

$ErrorActionPreference = "Stop"
$root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$server = Join-Path $root "server"
$dist = Join-Path $root $OutputDirectory
$safeVersion = [regex]::Replace($Version, "[^A-Za-z0-9._-]", "-")

if (Test-Path $dist) {
    Remove-Item $dist -Recurse -Force
}
New-Item $dist -ItemType Directory -Force | Out-Null

cargo test --offline --locked --manifest-path (Join-Path $server "Cargo.toml")
if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }
cargo build --release --offline --locked --manifest-path (Join-Path $server "Cargo.toml") --bin overprime-local-server --bin patch_client
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$release = Join-Path $server "target/release"
$serverExe = Join-Path $release "overprime-local-server.exe"
$patchExe = Join-Path $release "patch_client.exe"
$serverAsset = Join-Path $dist "overprime-local-server-$safeVersion-windows-x86_64.exe"
$patchAsset = Join-Path $dist "patch_client-$safeVersion-windows-x86_64.exe"
Copy-Item $serverExe $serverAsset
Copy-Item $patchExe $patchAsset

$packageRoot = Join-Path $dist "package"
$serverPackage = Join-Path $packageRoot "server"
New-Item (Join-Path $serverPackage "target/release") -ItemType Directory -Force | Out-Null
Copy-Item $serverExe (Join-Path $serverPackage "target/release/overprime-local-server.exe")
foreach ($directory in @("responses", "responses-auto-join", "site")) {
    Copy-Item (Join-Path $server $directory) $serverPackage -Recurse
}
foreach ($script in @("start-local.cmd", "start-network.cmd", "stop-server.cmd", "restore-original.cmd")) {
    Copy-Item (Join-Path $server $script) $serverPackage
}

$docsPackage = Join-Path $packageRoot "docs"
New-Item $docsPackage -ItemType Directory -Force | Out-Null
Copy-Item (Join-Path $root "docs/*") $docsPackage -Recurse
Copy-Item (Join-Path $root "README.md") $packageRoot
Copy-Item (Join-Path $root "REVISION_ACTUAL.md") $packageRoot

$toolsPackage = Join-Path $packageRoot "tools"
New-Item $toolsPackage -ItemType Directory -Force | Out-Null
Copy-Item $patchExe (Join-Path $toolsPackage "patch_client.exe")

$serverZip = Join-Path $dist "ParagonOverPrime-server-$safeVersion-windows-x86_64.zip"
Compress-Archive -Path (Join-Path $packageRoot "*") -DestinationPath $serverZip -Force

$files = Get-ChildItem $dist -File | Sort-Object Name
$lines = foreach ($file in $files) {
    if ($file.Name -ne "SHA256SUMS.txt") {
        $hash = Get-FileHash $file.FullName -Algorithm SHA256
        "$($hash.Hash.ToLowerInvariant())  $($file.Name)"
    }
}
$utf8 = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllLines((Join-Path $dist "SHA256SUMS.txt"), [string[]]$lines, $utf8)
Remove-Item $packageRoot -Recurse -Force

Get-ChildItem $dist -File | Select-Object Name, Length

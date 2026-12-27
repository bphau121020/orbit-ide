[CmdletBinding()]
param([switch]$Offline)

$ErrorActionPreference = 'Stop'
$native = Join-Path $PSScriptRoot '../native'
$pin = Get-Content -LiteralPath (Join-Path $native 'rust-toolchain.toml') -Raw
if ($pin -notmatch '(?m)^\s*channel\s*=\s*"(\d+\.\d+\.\d+)"\s*$') {
    throw 'Expected a pinned Rust version in native/rust-toolchain.toml'
}
$toolchain = $Matches[1]
if ($IsWindows -or $env:OS -eq 'Windows_NT') {
    $toolchain += '-x86_64-pc-windows-msvc'
}

function Invoke-OrbitCargo {
    param([string[]]$CargoArguments)
    Write-Host "cargo +$toolchain $CargoArguments"
    & rustup run $toolchain cargo @CargoArguments
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo exited with $LASTEXITCODE"
    }
}

$packages = @('-p', 'orbit_core', '-p', 'orbit_models', '-p', 'orbit_tasks')
$options = @('--locked', '--target-dir', 'target/orbit-core', '-j', '1')
if ($Offline) {
    $options += '--offline'
}

Push-Location -LiteralPath $native
try {
    Invoke-OrbitCargo (@('fmt') + $packages + @('--', '--check'))
    Invoke-OrbitCargo (@('clippy') + $options + $packages + @('--all-targets', '--no-deps', '--', '-D', 'warnings'))
    Invoke-OrbitCargo (@('test') + $options + $packages)
} finally {
    Pop-Location
}

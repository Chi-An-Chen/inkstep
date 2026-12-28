# Build locally on Windows x64 with Rust stable and the MSVC C++ build tools.
# Set -Target to another x86_64 Rust Windows target if needed.
param(
    [ValidateSet("x86_64-pc-windows-msvc","x86_64-pc-windows-gnu","x86_64-pc-windows-gnullvm")]
    [string] $Target = "x86_64-pc-windows-msvc"
)
$ErrorActionPreference = "Stop"
Push-Location (Join-Path $PSScriptRoot "..")
try {
    cargo test --locked -p inkstep-core
    if ($LASTEXITCODE -ne 0) { throw "Core tests failed." }
    cargo build --locked --release --target $Target -p inkstep
    if ($LASTEXITCODE -ne 0) { throw "Windows build failed." }
    $metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw "Unable to locate Cargo's target directory." }
    $binary = Join-Path $metadata.target_directory "$Target/release/inkstep.exe"
    Get-Item -LiteralPath $binary
}
finally {
    Pop-Location
}

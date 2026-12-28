# Build locally on Windows x64 with Rust stable and the MSVC C++ build tools.
# Set -Target to another x86_64 Rust Windows target if needed.
param(
    [ValidateSet("x86_64-pc-windows-msvc","x86_64-pc-windows-gnu","x86_64-pc-windows-gnullvm")]
    [string] $Target = "x86_64-pc-windows-msvc"
)
$ErrorActionPreference = "Stop"
$oldFlags = $env:CARGO_ENCODED_RUSTFLAGS
Push-Location (Join-Path $PSScriptRoot "..")
try {
    cargo test --locked -p inkstep-core
    if ($LASTEXITCODE -ne 0) { throw "Core tests failed." }

    # Strip local paths from Rust panic locations, including dependency sources.
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME ".cargo" }
    $cargoHome = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($cargoHome)
    $flags = @()
    if ($oldFlags) { $flags += $oldFlags }
    elseif ($env:RUSTFLAGS) { $flags += $env:RUSTFLAGS.Trim() -split ' +' }
    $flags += "--remap-path-prefix=$($PWD.Path)=inkstep"
    $flags += "--remap-path-prefix=$cargoHome=cargo"
    $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
    cargo build --locked --release --target $Target -p inkstep
    if ($LASTEXITCODE -ne 0) { throw "Windows build failed." }
    $metadata = cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw "Unable to locate Cargo's target directory." }
    $binary = Join-Path $metadata.target_directory "$Target/release/inkstep.exe"
    $dist = Join-Path $PWD.Path "dist/Inkstep-Windows-x64"
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    $app = Join-Path $dist "Inkstep-Windows-x64.exe"
    Copy-Item -LiteralPath $binary -Destination $app -Force
    foreach ($notice in @("LICENSE", "ARTWORK.md", "THIRD-PARTY-NOTICES.txt")) {
        Copy-Item -LiteralPath $notice -Destination $dist -Force
    }
    Get-Item -LiteralPath $app
}
finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $oldFlags
    Pop-Location
}

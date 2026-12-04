param(
    [ValidateSet("Valgrind", "Callgrind")]
    [string]$Tool = "Callgrind"
)

$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")
New-Item -ItemType Directory -Force -Path "target/profiling" | Out-Null

if (-not (Get-Command valgrind -ErrorAction SilentlyContinue)) {
    throw "Valgrind is required but was not found in PATH. Use Linux or WSL and install Valgrind."
}

cargo build --release --example profile_codec

switch ($Tool) {
    "Valgrind" {
        valgrind --tool=memcheck --leak-check=full --show-leak-kinds=all --error-exitcode=99 target/release/examples/profile_codec.exe
    }
    "Callgrind" {
        valgrind --tool=callgrind --cache-sim=yes --branch-sim=yes --callgrind-out-file=target/profiling/callgrind.out target/release/examples/profile_codec.exe
        Write-Host "Callgrind report: target/profiling/callgrind.out"
    }
}

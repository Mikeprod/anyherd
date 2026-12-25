# Measures line coverage for the workspace with cargo-llvm-cov.
#
# Writes into target/coverage/:
#   summary.json  totals and per-file line coverage (cargo llvm-cov JSON)
#   html/         browsable report (open html/index.html)
#   badge.json    shields.io endpoint data for a coverage badge
#
# Needs: cargo binstall -y cargo-llvm-cov (or cargo install cargo-llvm-cov --locked), and rustup component add llvm-tools-preview.
# Live integration tests are #[ignore] and are not part of the measurement.
# Test-only files (tests/ folders, *_tests.rs, live_tests/) are excluded, so the
# figure reflects production code. Live helpers would otherwise count as 0%.

param(
    [switch]$NoHtml
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$out = Join-Path $root 'target/coverage'
New-Item -ItemType Directory -Force -Path $out | Out-Null

if (-not (Get-Command cargo-llvm-cov -ErrorAction SilentlyContinue)) {
    throw 'cargo-llvm-cov is not installed. Run: cargo binstall -y cargo-llvm-cov (or: cargo install cargo-llvm-cov --locked)'
}

# Accepts both / and \ because Windows paths use backslashes.
$ignore = '([/\\]tests?[/\\]|_tests\.rs$|live_tests[/\\]|[/\\]tests\.rs$)'

# Run the tests once and record coverage; the report commands reuse that data.
cargo llvm-cov --workspace --ignore-filename-regex $ignore --json --output-path (Join-Path $out 'summary.json')
if ($LASTEXITCODE -ne 0) { throw "cargo llvm-cov failed with exit code $LASTEXITCODE" }

if (-not $NoHtml) {
    cargo llvm-cov report --html --ignore-filename-regex $ignore --output-dir $out
    if ($LASTEXITCODE -ne 0) { throw "html report failed with exit code $LASTEXITCODE" }
}

$summary = Get-Content (Join-Path $out 'summary.json') -Raw | ConvertFrom-Json
$lines = $summary.data[0].totals.lines
$percent = [math]::Floor($lines.percent)

# Colour bands follow the usual shields.io coverage scale.
$color = if ($percent -ge 90) { 'brightgreen' }
    elseif ($percent -ge 80) { 'green' }
    elseif ($percent -ge 70) { 'yellowgreen' }
    elseif ($percent -ge 60) { 'yellow' }
    else { 'red' }

$badge = [ordered]@{
    schemaVersion = 1
    label         = 'coverage'
    message       = "$percent%"
    color         = $color
}
$badge | ConvertTo-Json | Set-Content -Path (Join-Path $out 'badge.json') -Encoding utf8

Write-Output ("Line coverage: {0:N2}% ({1} of {2} lines)" -f $lines.percent, $lines.covered, $lines.count)
Write-Output "Badge data: $(Join-Path $out 'badge.json') ($percent%, $color)"
if (-not $NoHtml) { Write-Output "HTML report: $(Join-Path $out 'html/index.html')" }

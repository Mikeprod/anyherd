# Runs the local checks from CLAUDE.md in order and stops at the first failure.
# Usage (from the repo root):  powershell -ExecutionPolicy Bypass -File scripts\check.ps1
# Nothing is written except build output under target\.

$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)

function Invoke-Step {
    param([string]$Name, [scriptblock]$Command)
    Write-Host "== $Name" -ForegroundColor Cyan
    & $Command
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FAILED: $Name (exit $LASTEXITCODE)" -ForegroundColor Red
        exit $LASTEXITCODE
    }
}

Invoke-Step 'format' { cargo fmt --all --check }

# Every lint in [workspace.lints] (Cargo.toml) is an error, in library, binary and test code.
# clippy.toml lets unit tests unwrap, expect and panic.
Invoke-Step 'clippy' {
    cargo clippy --workspace --all-targets -- -D warnings
}

Invoke-Step 'tests' { cargo test --workspace }

Invoke-Step 'probe tests' { python -I scripts/tests/test_probe_anytype.py }

Invoke-Step 'module map' { python -I scripts/checks/check_modules_map.py }

Invoke-Step 'agent sync tests' { python -I scripts/tests/test_sync_agents.py }

Invoke-Step 'agent copies' { python -I scripts/agents/sync_agents.py --check }

Invoke-Step 'architecture' { python -I scripts/checks/check_architecture.py }

Invoke-Step 'decision records' { python -I scripts/checks/check_adr.py }

Invoke-Step 'app version tests' { python -I scripts/tests/test_check_app_version.py }
Invoke-Step 'app version' { python -I scripts/checks/check_app_version.py }

Invoke-Step 'user doc links' { python -I scripts/checks/check_links.py }

Write-Host 'All checks passed.' -ForegroundColor Green

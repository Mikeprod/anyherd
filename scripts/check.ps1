# Runs the local checks from CLAUDE.md in order and stops at the first failure.
# Usage (from the repo root):
#   powershell -ExecutionPolicy Bypass -File scripts\check.ps1                 run every step
#   powershell -ExecutionPolicy Bypass -File scripts\check.ps1 -List           print the step names
#   powershell -ExecutionPolicy Bypass -File scripts\check.ps1 -Only 'module map'   run only that step
#   powershell -ExecutionPolicy Bypass -File scripts\check.ps1 -Skip tests     leave that step out
# Step names are the quoted names below and in scripts/check.sh, which must match
# (scripts/tests/test_check_scripts.py checks it).
# Nothing is written except build output under target\.

param(
    [switch]$List,
    [string[]]$Only = @(),
    [string[]]$Skip = @()
)

$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)

# A misspelt name would otherwise run nothing, or everything, without a word.
if (-not $List) {
    $known = & $PSCommandPath -List
    foreach ($name in @($Only + $Skip)) {
        if ($known -notcontains $name) {
            Write-Error "unknown step: $name (see -List)"
            exit 2
        }
    }
}

$script:Ran = 0

function Test-Selected {
    param([string]$Name)
    if ($Only.Count -gt 0) { return ($Only -contains $Name) }
    return -not ($Skip -contains $Name)
}

function Invoke-Step {
    param([string]$Name, [scriptblock]$Command)
    if ($List) {
        Write-Output $Name
        return
    }
    if (-not (Test-Selected $Name)) { return }
    $script:Ran++
    Write-Output "== $Name"
    & $Command
    if ($LASTEXITCODE -ne 0) {
        Write-Error "FAILED: $Name (exit $LASTEXITCODE)"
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

Invoke-Step 'probe tests' { python -I -m unittest discover -s scripts/tests -t . -p test_probe_anytype.py }

Invoke-Step 'module map tests' { python -I -m unittest discover -s scripts/tests -t . -p test_check_modules_map.py }

Invoke-Step 'module map' { python -I scripts/checks/check_modules_map.py }

Invoke-Step 'CLAUDE.md size tests' { python -I -m unittest discover -s scripts/tests -t . -p test_check_claude_md_size.py }

Invoke-Step 'CLAUDE.md size' { python -I scripts/checks/check_claude_md_size.py }

Invoke-Step 'agent sync tests' { python -I -m unittest discover -s scripts/tests -t . -p test_sync_agents.py }

Invoke-Step 'agent copies' { python -I scripts/agents/sync_agents.py --check }

Invoke-Step 'agent rules tests' { python -I -m unittest discover -s scripts/tests -t . -p test_check_agent_rules.py }

Invoke-Step 'agent rules' { python -I scripts/checks/check_agent_rules.py }

Invoke-Step 'check scripts match' { python -I -m unittest discover -s scripts/tests -t . -p test_check_scripts.py }

Invoke-Step 'architecture' { python -I scripts/checks/check_architecture.py }

Invoke-Step 'decision records' { python -I scripts/checks/check_adr.py }

Invoke-Step 'app version tests' { python -I -m unittest discover -s scripts/tests -t . -p test_check_app_version.py }
Invoke-Step 'app version' { python -I scripts/checks/check_app_version.py }

Invoke-Step 'doc links' { python -I scripts/checks/check_links.py }

if ($List) { exit 0 }
if ($script:Ran -eq 0) {
    Write-Error 'no step selected'
    exit 2
}
Write-Output 'All checks passed.'

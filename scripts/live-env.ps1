# Sets the environment for the live tests (docs/LIVE-TESTS.md). Run it from the
# repository root and dot-source it:
#   . .\scripts\live-env.ps1
# It reads the key from the key file and never prints it. The two scratch spaces
# are found by name by scripts\live\probe_anytype.py, which must pass before anything
# is exported. Uses $env:PYTHON if set, else python.

$ErrorActionPreference = 'Stop'
$InformationPreference = 'Continue'

$python = if ($env:PYTHON) { $env:PYTHON } else { 'python' }

# The optional .env.live (or $env:ANYHERD_ENV_FILE): NAME=value lines, ANYHERD_* names
# only. A variable already set in the session wins, except the two space ids, which the
# probe sets. The key is refused here.
$envFile = if ($env:ANYHERD_ENV_FILE) { $env:ANYHERD_ENV_FILE } else { '.env.live' }
if (Test-Path $envFile) {
    foreach ($raw in Get-Content $envFile) {
        $line = $raw.TrimEnd("`r", "`n").Trim()
        if ($line -eq '' -or $line.StartsWith('#') -or -not $line.Contains('=')) { continue }
        $name, $value = $line -split '=', 2
        $name = $name.Trim()
        if ($name -eq 'ANYHERD_API_KEY') { throw "${envFile}: the key is not read from a file here. Use the key file (ANYHERD_KEY_FILE)." }
        if ($name -notlike 'ANYHERD_*') { continue }
        if (-not [Environment]::GetEnvironmentVariable($name)) { Set-Item -Path "env:$name" -Value $value.Trim() }
    }
}

$env:ANYHERD_URL = if ($env:ANYHERD_URL) { $env:ANYHERD_URL } else { 'http://127.0.0.1:31009' }

if (-not $env:ANYHERD_API_KEY) {
    $keyPath = if ($env:ANYHERD_KEY_FILE) { $env:ANYHERD_KEY_FILE } else { Join-Path $HOME '.config/anyherd/key' }
    if (Test-Path $keyPath) { $env:ANYHERD_API_KEY = (Get-Content $keyPath -Raw).Trim() }
}

if (-not (Test-Path 'scripts\live\probe_anytype.py')) { throw 'Run this from the repository root: . .\scripts\live-env.ps1' }
$probeOutput = & $python -I scripts\live\probe_anytype.py
if ($LASTEXITCODE -ne 0) { throw 'The live test setup check failed. See the message above.' }

foreach ($line in $probeOutput) {
    $name, $value = $line.TrimEnd("`r") -split '=', 2
    switch ($name) {
        'ANYHERD_URL' { $env:ANYHERD_URL = $value }
        'ANYHERD_TEST_SPACE' { $env:ANYHERD_TEST_SPACE = $value }
        'ANYHERD_TARGET_SPACE' { $env:ANYHERD_TARGET_SPACE = $value }
    }
}
Write-Information "live env: source=$($env:ANYHERD_TEST_SPACE) target=$($env:ANYHERD_TARGET_SPACE) url=$($env:ANYHERD_URL). key loaded, not shown."

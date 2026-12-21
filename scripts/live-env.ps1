# Sets the environment for the live tests (docs/LIVE-TESTS.md). Run it from the
# repository root and dot-source it:
#   . .\scripts\live-env.ps1
# It reads the key from the key file and never prints it. The two scratch spaces
# are found by name by scripts\probe_anytype.py, which must pass before anything
# is exported. Uses $env:PYTHON if set, else python.

$ErrorActionPreference = 'Stop'

$python = if ($env:PYTHON) { $env:PYTHON } else { 'python' }

# The optional .env.live (or $env:ANYTERM_ENV_FILE): NAME=value lines, ANYTERM_* names
# only. A variable already set in the session wins, except the two space ids, which the
# probe sets. The key is refused here.
$envFile = if ($env:ANYTERM_ENV_FILE) { $env:ANYTERM_ENV_FILE } else { '.env.live' }
if (Test-Path $envFile) {
    foreach ($raw in Get-Content $envFile) {
        $line = $raw.TrimEnd("`r", "`n").Trim()
        if ($line -eq '' -or $line.StartsWith('#') -or -not $line.Contains('=')) { continue }
        $name, $value = $line -split '=', 2
        $name = $name.Trim()
        if ($name -eq 'ANYTERM_API_KEY') { throw "${envFile}: the key is not read from a file here. Use the key file (ANYTERM_KEY_FILE)." }
        if ($name -notlike 'ANYTERM_*') { continue }
        if (-not [Environment]::GetEnvironmentVariable($name)) { Set-Item -Path "env:$name" -Value $value.Trim() }
    }
}

$env:ANYTERM_URL = if ($env:ANYTERM_URL) { $env:ANYTERM_URL } else { 'http://127.0.0.1:31009' }

if (-not $env:ANYTERM_API_KEY) {
    $keyPath = if ($env:ANYTERM_KEY_FILE) { $env:ANYTERM_KEY_FILE } else { Join-Path $HOME '.config/anyterm/key' }
    if (Test-Path $keyPath) { $env:ANYTERM_API_KEY = (Get-Content $keyPath -Raw).Trim() }
}

if (-not (Test-Path 'scripts\probe_anytype.py')) { throw 'Run this from the repository root: . .\scripts\live-env.ps1' }
$probeOutput = & $python -I scripts\probe_anytype.py
if ($LASTEXITCODE -ne 0) { throw 'The live test setup check failed. See the message above.' }

foreach ($line in $probeOutput) {
    $name, $value = $line.TrimEnd("`r") -split '=', 2
    switch ($name) {
        'ANYTERM_URL' { $env:ANYTERM_URL = $value }
        'ANYTERM_TEST_SPACE' { $env:ANYTERM_TEST_SPACE = $value }
        'ANYTERM_TARGET_SPACE' { $env:ANYTERM_TARGET_SPACE = $value }
    }
}
Write-Host "live env: source=$($env:ANYTERM_TEST_SPACE) target=$($env:ANYTERM_TARGET_SPACE) url=$($env:ANYTERM_URL). key loaded, not shown."

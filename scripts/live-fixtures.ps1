# Makes the objects that three live tests need in the source scratch space
# (docs/LIVE-TESTS.md, "Fixtures"). Run after loading the environment:
#   . .\scripts\live-env.ps1
#   .\scripts\live-fixtures.ps1
# Idempotent: an object that already exists by name is reused, not made again.
# It writes only to ANYHERD_TEST_SPACE, and prints the three variables to set.

$ErrorActionPreference = 'Stop'
$InformationPreference = 'Continue'
if (-not $env:ANYHERD_TEST_SPACE -or -not $env:ANYHERD_API_KEY) {
    throw 'Load the environment first: . .\scripts\live-env.ps1'
}
$python = if ($env:PYTHON) { $env:PYTHON } else { 'python' }
$verified = & $python -I scripts\live\probe_anytype.py
if ($LASTEXITCODE -ne 0) { throw 'The live test setup check failed. See the message above.' }
if (-not ($verified -contains "ANYHERD_TEST_SPACE=$($env:ANYHERD_TEST_SPACE)")) {
    throw 'ANYHERD_TEST_SPACE is not the source scratch space. Load the environment: . .\scripts\live-env.ps1'
}

$base = $env:ANYHERD_URL
$space = $env:ANYHERD_TEST_SPACE
$headers = @{ Authorization = "Bearer $($env:ANYHERD_API_KEY)"; 'Anytype-Version' = '2025-11-08' }
$json = 'application/json'

function Get-ActiveByName([string]$name) {
    $r = Invoke-RestMethod -Uri "$base/v2/spaces/$space/objects?limit=100" -Headers $headers
    return ($r.data | Where-Object { $_.name -eq $name } | Select-Object -First 1)
}
function Get-BinByName([string]$name) {
    $body = @{ filter = 'is_archived=true' } | ConvertTo-Json
    $r = Invoke-RestMethod -Method Post -Uri "$base/v2/spaces/$space/search?limit=100" -Headers $headers -Body $body -ContentType $json
    return ($r.data | Where-Object { $_.name -eq $name } | Select-Object -First 1)
}
function New-Task {
    [CmdletBinding(SupportsShouldProcess)]
    param([string]$name)
    $body = @{ type = 'task'; name = $name; template = 'none' } | ConvertTo-Json
    if($PSCmdlet.ShouldProcess($name)){
        $r = Invoke-RestMethod -Method Post -Uri "$base/v2/spaces/$space/objects" -Headers $headers -Body $body -ContentType $json
    }
    return $r.id
}

# 1. Backup root: any ordinary object of the source space.
$backupName = 'anyherd-fixture-backup-root'
$backupRoot = (Get-ActiveByName $backupName)
if (-not $backupRoot) { $backupRoot = @{ id = (New-Task $backupName) } }

# 2. Bin target: an object archived into the source Bin.
$binName = 'anyherd-fixture-bin-target'
$binTarget = (Get-BinByName $binName)
if (-not $binTarget) {
    $id = (New-Task $binName)
    Invoke-RestMethod -Method Delete -Uri "$base/v2/spaces/$space/objects/$id" -Headers $headers | Out-Null
    $binTarget = @{ id = $id }
}

# 3. Bin root: an ordinary object whose body mentions the archived object.
$rootName = 'anyherd-fixture-bin-root'
$binRoot = (Get-ActiveByName $rootName)
if (-not $binRoot) {
    $id = (New-Task $rootName)
    $text = "<mention object_id=`"$($binTarget.id)`">$binName</mention>"
    $body = @{ ops = @(@{ op = 'insert_blocks'; blocks = @(@{ type = 'paragraph'; text = $text }) }) } | ConvertTo-Json -Depth 6
    Invoke-RestMethod -Method Patch -Uri "$base/v2/spaces/$space/objects/$id" -Headers $headers -Body $body -ContentType $json | Out-Null
    $binRoot = @{ id = $id }
}

Write-Output 'Set these before running the live tests (or let this script print them to paste):'
Write-Information "`$env:ANYHERD_BACKUP_ROOT = '$($backupRoot.id)'"
Write-Information "`$env:ANYHERD_BIN_ROOT = '$($binRoot.id)'"
Write-Information "`$env:ANYHERD_BIN_TARGET = '$($binTarget.id)'"
$env:ANYHERD_BACKUP_ROOT = [string]$backupRoot.id
$env:ANYHERD_BIN_ROOT = [string]$binRoot.id
$env:ANYHERD_BIN_TARGET = [string]$binTarget.id

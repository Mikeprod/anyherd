# Lists the anyherd-fixture-* objects in the source scratch space, active and
# in the Bin. With -Yes it deletes them permanently. Without -Yes it only lists.
# Run after loading the environment:
#   . .\scripts\live-env.ps1
#   .\scripts\clear-live-fixtures.ps1          # list only
#   .\scripts\clear-live-fixtures.ps1 -Yes     # delete permanently
# The fixtures come back with scripts\live-fixtures.ps1.
# It writes only to ANYHERD_TEST_SPACE, and only to objects whose name starts with anyherd-fixture-.

param([switch]$Yes)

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
$prefix = 'anyherd-fixture-'

function Get-FixtureRow {
    $active = (Invoke-RestMethod -Uri "$base/v2/spaces/$space/objects?limit=100" -Headers $headers).data
    $body = @{ filter = 'is_archived=true' } | ConvertTo-Json
    $archived = (Invoke-RestMethod -Method Post -Uri "$base/v2/spaces/$space/search?limit=100" -Headers $headers -Body $body -ContentType $json).data
    $rows = @()
    foreach ($o in $active) {
        if ($o.name -and $o.name.StartsWith($prefix)) { $rows += [pscustomobject]@{ State = 'active'; Id = $o.id; Name = $o.name } }
    }
    foreach ($o in $archived) {
        if ($o.name -and $o.name.StartsWith($prefix)) { $rows += [pscustomobject]@{ State = 'archived'; Id = $o.id; Name = $o.name } }
    }
    return $rows
}

$rows = @(Get-FixtureRow)
Write-Information "space ${space}: $($rows.Count) anyherd-fixture-* object(s)"
foreach ($r in $rows) { Write-Information ("  {0,-9} {1}  {2}" -f $r.State, $r.Name, $r.Id) }

if ($rows.Count -eq 0) { return }
if (-not $Yes) {
    Write-Information 'Dry run: nothing deleted. Run with -Yes to delete these permanently.'
    return
}

foreach ($r in $rows) {
    if ($r.State -eq 'active') {
        # The API archives an active object first; the permanent delete needs the archived one.
        Invoke-RestMethod -Method Delete -Uri "$base/v2/spaces/$space/objects/$($r.Id)" -Headers $headers | Out-Null
    }
    Invoke-RestMethod -Method Delete -Uri "$base/v2/spaces/$space/objects/$($r.Id)?permanent=true" -Headers $headers | Out-Null
    Write-Information "deleted permanently: $($r.Name) $($r.Id)"
}

$left = @(Get-FixtureRow).Count
Write-Information "space ${space}: $left anyherd-fixture-* object(s) left"

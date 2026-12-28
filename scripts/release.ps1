# Cut a release: bump the version, date the CHANGELOG.md [Unreleased] section,
# run the local checks, commit, and create the tag.
#
# Usage (from the repo root):
#   powershell -ExecutionPolicy Bypass -File scripts/release.ps1 -Version 0.2.0
#
# It does NOT push. After it finishes, push the commit and the tag yourself;
# pushing the tag starts .github/workflows/release.yml, which publishes the release.
# See docs/RELEASE.md.

param(
    [Parameter(Mandatory = $true)]
    [string]$Version
)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

function Invoke-Step([string]$Label, [scriptblock]$Command) {
    Write-Output "==> $Label"
    & $Command
    if ($LASTEXITCODE -ne 0) { throw "$Label failed (exit $LASTEXITCODE)" }
}

if ($Version -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$') {
    throw "Version '$Version' must look like 0.2.0 or 0.2.0-rc.1"
}
$tag = "v$Version"

$branch = (git rev-parse --abbrev-ref HEAD).Trim()
if ($branch -ne 'main') { throw "Releases are cut from main; you are on '$branch'. Merge first." }
if (git status --porcelain) { throw 'The working tree is not clean. Commit or stash your changes first.' }
if (git tag --list $tag) { throw "The tag $tag already exists." }

$utf8 = New-Object System.Text.UTF8Encoding($false)

# The changelog's [Unreleased] section must have entries; it becomes this release's notes.
$changelogPath = Join-Path (Get-Location) 'CHANGELOG.md'
$changelog = [System.IO.File]::ReadAllText($changelogPath)
$unreleased = '## [Unreleased]'
if (-not $changelog.Contains($unreleased)) { throw 'CHANGELOG.md has no "## [Unreleased]" heading.' }
python -I scripts/release/changelog_notes.py Unreleased > $null
if ($LASTEXITCODE -ne 0) { throw 'The [Unreleased] section of CHANGELOG.md is empty. Add the release notes first.' }

$manifest = Join-Path (Get-Location) 'Cargo.toml'
$text = [System.IO.File]::ReadAllText($manifest)
if (-not [regex]::IsMatch($text, '(?m)^version = "[^"]+"')) { throw 'Could not find the version line in Cargo.toml.' }
$updated = [regex]::Replace($text, '(?m)^version = "[^"]+"', "version = `"$Version`"", 1)
# The inter-crate path dependencies carry a version for crates.io; keep them equal to the workspace version.
$pinPattern = '(?m)^(anyherd-\w+ = \{ path = "[^"]+", version = )"[^"]+"'
$pinned = [regex]::Matches($updated, $pinPattern).Count
if ($pinned -ne 5) { throw "Expected 5 inter-crate version pins in Cargo.toml, found $pinned." }
$updated = [regex]::Replace($updated, $pinPattern, ('${1}"' + $Version + '"'))
[System.IO.File]::WriteAllText($manifest, $updated, $utf8)

$date = Get-Date -Format 'yyyy-MM-dd'
$headingOnly = [regex]::new('(?m)^' + [regex]::Escape($unreleased))
$newChangelog = $headingOnly.Replace($changelog, "$unreleased`n`n## [$Version] - $date", 1)
[System.IO.File]::WriteAllText($changelogPath, $newChangelog, $utf8)

Invoke-Step 'Update Cargo.lock' { cargo update --workspace }
Invoke-Step 'Format check' { cargo fmt --all --check }
Invoke-Step 'Clippy' { cargo clippy --workspace --all-targets --locked -- -D warnings }
Invoke-Step 'Tests' { cargo test --workspace --locked }
Invoke-Step 'Module map' { python -I scripts/checks/check_modules_map.py }
Invoke-Step 'Release notes' { python -I scripts/release/changelog_notes.py $Version > $null }

Invoke-Step 'Commit' { git add Cargo.toml Cargo.lock CHANGELOG.md; git commit -m "chore(release): $tag" }
Invoke-Step 'Tag' { git tag -a $tag -m "anyherd $tag" }

Write-Output ''
Write-Output "Created commit and tag $tag locally. Nothing has been pushed."
Write-Output 'To publish the release, run:'
Write-Output "  git push origin main"
Write-Output "  git push origin $tag"

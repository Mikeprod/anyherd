# Settings for PSScriptAnalyzer, the PowerShell linter, used on the .ps1 scripts.
# Run with: Invoke-ScriptAnalyzer -Path scripts -Recurse -Settings PSScriptAnalyzerSettings.psd1
@{
    Severity            = @('Error', 'Warning', 'Information')
    IncludeDefaultRules = $true
}

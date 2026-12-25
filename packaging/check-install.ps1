# BuildWiz runs this before the install, after it and after the removal.
param([Parameter(Mandatory)] [string] $Moment)
if ($Moment -eq 'installed') {
    # The pipeline makes PowerShell wait for a program that has a window.
    & (Join-Path $env:LOCALAPPDATA 'Programs\KeyWiz\keywiz.exe') --self-check | Out-Host
    if ($LASTEXITCODE -ne 0) { throw 'The installed KeyWiz did not pass its own check.' }
}

param([Parameter(Mandatory = $true)][string]$ArtifactDir)

$ErrorActionPreference = 'Stop'
$ArtifactDir = (Resolve-Path $ArtifactDir).Path
$Installer = Join-Path $ArtifactDir 'install.ps1'
$Archive = Join-Path $ArtifactDir 'addskill-windows-x64.zip'
$Workspace = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $Workspace | Out-Null
$OriginalPath = [Environment]::GetEnvironmentVariable('Path', 'User')
$CheckUserPath = $env:GITHUB_ACTIONS -eq 'true'
try {
    $InstallDir = Join-Path $Workspace 'install path'
    & $Installer -Archive $Archive -InstallDir $InstallDir
    if ([Environment]::GetEnvironmentVariable('Path', 'User') -cne $OriginalPath) {
        throw 'Default installation changed the user PATH.'
    }
    $Exe = Join-Path $InstallDir 'addskill.exe'
    $Version = & $Exe --version
    if ($LASTEXITCODE -ne 0 -or $Version -notmatch '^addskill \d+\.\d+\.\d+$') {
        throw 'Unexpected Windows CLI version.'
    }
    & $Exe --help
    if ($LASTEXITCODE -ne 0) { throw 'Could not run Windows CLI help.' }
    $Previous = (Get-FileHash -LiteralPath $Exe).Hash
    $Refused = $false
    try { & $Installer -Archive $Archive -InstallDir $InstallDir }
    catch {
        if ($_.Exception.Message -notmatch 'already exists') { throw }
        $Refused = $true
    }
    if (-not $Refused -or (Get-FileHash -LiteralPath $Exe).Hash -ne $Previous) {
        throw 'Installer failed to preserve an existing executable.'
    }
    if ($CheckUserPath) {
        $OptInDir = Join-Path $Workspace 'opt-in'
        & $Installer -Archive $Archive -InstallDir $OptInDir -AddToPath
        $Entries = [Environment]::GetEnvironmentVariable('Path', 'User') -split ';'
        if (@($Entries | Where-Object { $_ -eq $OptInDir }).Count -ne 1) {
            throw 'Opt-in did not register the install directory once.'
        }
        Remove-Item -LiteralPath (Join-Path $OptInDir 'addskill.exe')
        & $Installer -Archive $Archive -InstallDir $OptInDir -AddToPath
        $Entries = [Environment]::GetEnvironmentVariable('Path', 'User') -split ';'
        if (@($Entries | Where-Object { $_ -eq $OptInDir }).Count -ne 1) {
            throw 'Reinstall duplicated the PATH entry.'
        }
    }
    $BadZip = Join-Path $Workspace 'modified.zip'
    Set-Content -LiteralPath $BadZip -Value 'modified'
    $Refused = $false
    try { & $Installer -Archive $BadZip -InstallDir (Join-Path $Workspace 'bad') }
    catch {
        if ($_.Exception.Message -notmatch 'checksum mismatch') { throw }
        $Refused = $true
    }
    if (-not $Refused -or (Test-Path (Join-Path $Workspace 'bad/addskill.exe'))) {
        throw 'Installer accepted a changed archive.'
    }
} finally {
    if ($CheckUserPath) {
        [Environment]::SetEnvironmentVariable('Path', $OriginalPath, 'User')
    }
    Remove-Item -LiteralPath $Workspace -Recurse -Force
}

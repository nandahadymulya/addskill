param([Parameter(Mandatory = $true)][string]$ArtifactDir)

$ErrorActionPreference = 'Stop'
$ArtifactDir = (Resolve-Path $ArtifactDir).Path
$Installer = Join-Path $ArtifactDir 'install.ps1'
$Archive = Join-Path $ArtifactDir 'addskill-windows-x64.zip'
$Workspace = Join-Path ([IO.Path]::GetTempPath()) ([IO.Path]::GetRandomFileName())
New-Item -ItemType Directory -Path $Workspace | Out-Null
try {
    $InstallDir = Join-Path $Workspace 'install path'
    & $Installer -Archive $Archive -InstallDir $InstallDir -NoPath
    $Exe = Join-Path $InstallDir 'addskill.exe'
    $Version = & $Exe --version
    if ($LASTEXITCODE -ne 0 -or $Version -notmatch '^addskill \d+\.\d+\.\d+$') {
        throw 'Unexpected Windows CLI version.'
    }
    & $Exe --help
    if ($LASTEXITCODE -ne 0) { throw 'Could not run Windows CLI help.' }
    $Previous = (Get-FileHash -LiteralPath $Exe).Hash
    $Refused = $false
    try { & $Installer -Archive $Archive -InstallDir $InstallDir -NoPath }
    catch {
        if ($_.Exception.Message -notmatch 'already exists') { throw }
        $Refused = $true
    }
    if (-not $Refused -or (Get-FileHash -LiteralPath $Exe).Hash -ne $Previous) {
        throw 'Installer failed to preserve an existing executable.'
    }
    $BadZip = Join-Path $Workspace 'modified.zip'
    Set-Content -LiteralPath $BadZip -Value 'modified'
    $Refused = $false
    try { & $Installer -Archive $BadZip -InstallDir (Join-Path $Workspace 'bad') -NoPath }
    catch {
        if ($_.Exception.Message -notmatch 'checksum mismatch') { throw }
        $Refused = $true
    }
    if (-not $Refused -or (Test-Path (Join-Path $Workspace 'bad/addskill.exe'))) {
        throw 'Installer accepted a changed archive.'
    }
} finally {
    Remove-Item -LiteralPath $Workspace -Recurse -Force
}

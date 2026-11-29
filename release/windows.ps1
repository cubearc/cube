param(
    [Parameter(Mandatory)][string]$Version,
    [Parameter(Mandatory)][string]$Assets,
    [string]$PreviousVersion,
    [string]$PreviousAssets
)

$ErrorActionPreference = 'Stop'
$installDirectory = Join-Path $env:ProgramFiles 'Cube'
$msiSuffix = 'x86_64-pc-windows-msvc.msi'
$installer = (Resolve-Path (Join-Path $Assets "cube-$Version-$msiSuffix")).Path
$zip = Resolve-Path (Join-Path $Assets "cube-$Version-x86_64-pc-windows-msvc.zip")

function Assert-Cube([string]$ExpectedVersion, [string]$Executable) {
    if ((& $Executable --version) -cne "cube $ExpectedVersion" -or $LASTEXITCODE -ne 0) {
        throw "Unexpected CLI version for $Executable"
    }
    if ((& $Executable decode base64 'SGVsbG8=' --output raw) -cne 'Hello' -or $LASTEXITCODE -ne 0) {
        throw "Unexpected CLI result for $Executable"
    }
}

function Assert-Unsigned([string]$File) {
    if ((Get-AuthenticodeSignature $File).Status -ne 'NotSigned') {
        throw "Artifact differs from the documented unsigned Windows policy: $File"
    }
}

function Invoke-Msi([string]$Mode, [string]$File, [string]$LogName) {
    $logFile = Join-Path $scratch "$LogName.log"
    $process = Start-Process -FilePath msiexec.exe -ArgumentList "$Mode `"$File`" /qn /norestart /L*v `"$logFile`"" -PassThru -Wait
    if ($process.ExitCode -ne 0) {
        Get-Content $logFile | Select-Object -Last 35
        throw "msiexec returned $($process.ExitCode) for $Mode $File"
    }
}

function Refresh-Path {
    $env:PATH = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' +
                [Environment]::GetEnvironmentVariable('Path', 'User')
}

function Assert-Installed([string]$ExpectedVersion) {
    Refresh-Path
    $found = @(where.exe cube.exe)
    if ($LASTEXITCODE -ne 0 -or $found.Count -ne 1 -or $found[0] -ne (Join-Path $installDirectory 'cube.exe')) {
        throw 'The machine PATH did not resolve only the installed Cube CLI'
    }
    $versionOutput = & "$PSHOME/pwsh.exe" -NoProfile -NonInteractive -Command 'cube --version'
    if ($LASTEXITCODE -ne 0 -or $versionOutput -cne "cube $ExpectedVersion") {
        throw 'A new shell did not resolve the expected Cube version'
    }
    Assert-Cube $ExpectedVersion $found[0]
    foreach ($notice in @('LICENSE', 'THIRD_PARTY_NOTICES')) {
        if (-not (Test-Path (Join-Path $installDirectory $notice))) { throw "Missing installed $notice" }
    }
}

$scratch = Join-Path $env:RUNNER_TEMP ("cube-msi-" + [guid]::NewGuid())
New-Item $scratch -ItemType Directory | Out-Null
try {
    Assert-Unsigned $installer
    $portableDirectory = Join-Path $scratch 'portable'
    $portable = Join-Path $portableDirectory 'cube.exe'
    if ($PreviousVersion) {
        $olderZip = Join-Path $PreviousAssets "cube-$PreviousVersion-x86_64-pc-windows-msvc.zip"
        Expand-Archive $olderZip $portableDirectory
        Assert-Cube $PreviousVersion $portable
    }
    Expand-Archive $zip $portableDirectory -Force
    Assert-Unsigned $portable
    Assert-Cube $Version $portable
    foreach ($notice in @('LICENSE', 'THIRD_PARTY_NOTICES')) {
        if (-not (Test-Path (Join-Path $scratch "portable/$notice"))) { throw "Missing portable $notice" }
    }
    Remove-Item $portableDirectory -Recurse -Force
    if (Test-Path $portable) { throw 'Portable removal left an executable' }
    if ($PreviousVersion) {
        Write-Host "Verified portable replacement $PreviousVersion to $Version."
        $previous = (Resolve-Path (Join-Path $PreviousAssets "cube-$PreviousVersion-$msiSuffix")).Path
        Invoke-Msi /i $previous install-previous
        Assert-Installed $PreviousVersion
        Invoke-Msi /i $installer upgrade
        Assert-Installed $Version
        $products = @(Get-ItemProperty 'HKLM:/SOFTWARE/Microsoft/Windows/CurrentVersion/Uninstall/*' |
            Where-Object DisplayName -eq 'Cube CLI')
        if ($products.Count -ne 1 -or $products[0].DisplayVersion -ne $Version) {
            throw 'MSI upgrade left a stale product registration'
        }
        Invoke-Msi /x $installer remove-upgraded
    }
    Invoke-Msi /i $installer install-fresh
    Assert-Installed $Version
    Invoke-Msi /x $installer remove
    Refresh-Path
    if ((Test-Path $installDirectory) -or
        (($env:PATH -split ';').TrimEnd('\') -contains $installDirectory) -or
        (Get-Command cube.exe -ErrorAction SilentlyContinue)) {
        throw 'Uninstall left Cube files, a PATH entry or a stale binary'
    }
    Write-Host "Verified Cube $Version. Validated portable ZIP, unsigned policy, MSI install, new shell and removal."
    if ($PreviousVersion) { Write-Host "Verified MSI upgrade $PreviousVersion to $Version." }
} finally {
    Remove-Item $scratch -Recurse -Force
}

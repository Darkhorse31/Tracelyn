param(
    [Parameter(Mandatory)]
    [ValidateSet('MSI', 'NSIS')]
    [string]$Format
)

$ErrorActionPreference = 'Stop'

if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'This installer smoke test requires a disposable GitHub-hosted Windows runner.'
}

$project = Split-Path -Parent $PSScriptRoot
$version = (Get-Content (Join-Path $project 'src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json).version
$bundles = Join-Path $project 'src-tauri/target/debug/bundle'
$msi = (Get-Item -LiteralPath (Join-Path $bundles "msi/Tracelyn_${version}_x64_en-US.msi")).FullName
$nsis = (Get-Item -LiteralPath (Join-Path $bundles "nsis/Tracelyn_${version}_x64-setup.exe")).FullName
$scratch = (New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP "tracelyn-installers-$([guid]::NewGuid().ToString('N'))")).FullName
$notices = [ordered]@{
    'LICENSE.txt' = 'LICENSE'
    'THIRD-PARTY-NOTICES.txt' = 'src-tauri/windows-notices/THIRD-PARTY-NOTICES.txt'
    'RUST-LIBRARY-COPYRIGHT.html' = 'src-tauri/windows-notices/RUST-LIBRARY-COPYRIGHT.html'
}

function Invoke-Installer([string]$Executable, [string]$Arguments) {
    $process = Start-Process -FilePath $Executable -ArgumentList $Arguments -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        throw "$([IO.Path]::GetFileName($Executable)) exited with code $($process.ExitCode)."
    }
}

function Test-InstalledApplication([string]$Directory) {
    $app = Get-Item -LiteralPath (Join-Path $Directory 'tracelyn.exe')
    if ($app.VersionInfo.ProductVersion -ne $version) {
        throw "The installed Tracelyn executable reported $($app.VersionInfo.ProductVersion)."
    }
    foreach ($notice in $notices.GetEnumerator()) {
        $expected = Get-FileHash -LiteralPath (Join-Path $project $notice.Value)
        $installed = Get-FileHash -LiteralPath (Join-Path $Directory $notice.Key)
        if ($installed.Hash -ne $expected.Hash) { throw "Installed notice differs: $($notice.Key)" }
    }

    $webviewProfile = Join-Path $scratch 'webview'
    $stdout = Join-Path $scratch 'app-stdout.txt'
    $stderr = Join-Path $scratch 'app-stderr.txt'
    $appProcess = Start-Process -FilePath $app.FullName -WorkingDirectory $Directory -WindowStyle Hidden -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr -Environment @{
        WEBVIEW2_USER_DATA_FOLDER = $webviewProfile
    }
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(60)
        do {
            if ($appProcess.HasExited) { throw "Installed Tracelyn exited with code $($appProcess.ExitCode)." }
            $appProcess.Refresh()
            $webview = Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" | Where-Object {
                $_.SessionId -eq $appProcess.SessionId -and
                $_.CommandLine -and $_.CommandLine.IndexOf($webviewProfile, [StringComparison]::OrdinalIgnoreCase) -ge 0
            } | Select-Object -First 1
            if ($appProcess.MainWindowHandle -ne 0 -and $appProcess.MainWindowTitle -eq 'Tracelyn' -and $webview) {
                Write-Output "Installed Tracelyn $version opened a window with its own WebView2 profile."
                return
            }
            Start-Sleep -Milliseconds 500
        } while ([DateTime]::UtcNow -lt $deadline)
        $appProcess.Refresh()
        throw "Installed Tracelyn did not start its window and WebView2 profile. Session $($appProcess.SessionId), window '$($appProcess.MainWindowTitle)'."
    } catch {
        Get-Content -LiteralPath $stdout,$stderr -Tail 12
        throw
    } finally {
        if (-not $appProcess.HasExited) {
            Stop-Process -InputObject $appProcess -ErrorAction SilentlyContinue
            if (-not $appProcess.WaitForExit(10000)) { throw 'The installed test process did not exit.' }
        }
    }
}

function Confirm-Removed([string]$Directory) {
    foreach ($file in @('tracelyn.exe') + @($notices.Keys)) {
        if (Test-Path -LiteralPath (Join-Path $Directory $file)) {
            throw "Installed file remains after uninstall: $file"
        }
    }
}

if ($Format -eq 'MSI') {
    $msiDirectory = Join-Path $scratch 'msi'
    Invoke-Installer 'msiexec.exe' "/i `"$msi`" /qn /norestart INSTALLDIR=`"$msiDirectory`""
    try {
        Test-InstalledApplication $msiDirectory
    } finally {
        Invoke-Installer 'msiexec.exe' "/x `"$msi`" /qn /norestart"
        Confirm-Removed $msiDirectory
    }
    Write-Output 'MSI install, launch and uninstall passed.'
    return
}

$nsisDirectory = Join-Path $scratch 'nsis'
Invoke-Installer $nsis "/S /D=$nsisDirectory"
try {
    Test-InstalledApplication $nsisDirectory
} finally {
    Invoke-Installer (Join-Path $nsisDirectory 'uninstall.exe') '/S'
    Confirm-Removed $nsisDirectory
}
Write-Output 'NSIS install, launch and uninstall passed.'

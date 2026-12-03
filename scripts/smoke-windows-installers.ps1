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

    $portProbe = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
    try {
        $portProbe.Start()
        $port = $portProbe.LocalEndpoint.Port
    } finally {
        $portProbe.Stop()
    }
    $stdout = Join-Path $scratch 'app-stdout.txt'
    $stderr = Join-Path $scratch 'app-stderr.txt'
    $appProcess = Start-Process -FilePath $app.FullName -WorkingDirectory $Directory -WindowStyle Hidden -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr -Environment @{
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=$port --remote-debugging-address=127.0.0.1"
        WEBVIEW2_USER_DATA_FOLDER = Join-Path $scratch ("webview-$port")
    }
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds(60)
        $probe = 'No response yet.'
        do {
            if ($appProcess.HasExited) { throw "Installed Tracelyn exited with code $($appProcess.ExitCode)." }
            $pages = try {
                $response = Invoke-RestMethod -Uri "http://127.0.0.1:$port/json/list" -NoProxy -TimeoutSec 2 -ErrorAction Stop
                $probe = @($response | Select-Object type,url,title) | ConvertTo-Json -Compress
                $response
            } catch {
                $probe = $_.Exception.Message
                @()
            }
            if ($pages | Where-Object { $_.type -eq 'page' -and $_.url -match '^http://tauri\.localhost/' -and $_.title -eq 'Tracelyn' }) {
                Write-Output "Installed Tracelyn $version opened its bundled WebView."
                return
            }
            Start-Sleep -Milliseconds 250
        } while ([DateTime]::UtcNow -lt $deadline)
        $appProcess.Refresh()
        $webviews = @(Get-Process -Name 'msedgewebview2' -ErrorAction SilentlyContinue | Where-Object SessionId -eq $appProcess.SessionId).Count
        throw "The installed WebView did not become ready. Session $($appProcess.SessionId), window '$($appProcess.MainWindowTitle)', WebView2 processes $webviews. Probe: $probe"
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

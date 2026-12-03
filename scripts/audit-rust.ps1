param([switch]$Json)

$ErrorActionPreference = 'Stop'
$version = '0.23.0'
$asset = "cargo-audit-x86_64-pc-windows-msvc-v$version"
$digest = 'aafeb61206730029601a72e669a12231f8674427e6248d02f6cb382cb36d56b4'
$toolDirectory = Join-Path ([System.IO.Path]::GetTempPath()) "tracelyn-cargo-audit-$version"
$archive = Join-Path $toolDirectory "$asset.zip"
New-Item -ItemType Directory -Path $toolDirectory -Force | Out-Null

if (!(Test-Path -LiteralPath $archive) -or (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $digest) {
    $download = Join-Path $toolDirectory "$([guid]::NewGuid()).zip"
    try {
        Invoke-WebRequest -UseBasicParsing `
            -Uri "https://github.com/rustsec/rustsec/releases/download/cargo-audit/v$version/$asset.zip" `
            -OutFile $download
        if ((Get-FileHash -LiteralPath $download -Algorithm SHA256).Hash -ne $digest) {
            throw 'RustSec release checksum verification failed'
        }
        Move-Item -LiteralPath $download -Destination $archive -Force
    } finally {
        if (Test-Path -LiteralPath $download) { Remove-Item -LiteralPath $download }
    }
}

Expand-Archive -LiteralPath $archive -DestinationPath $toolDirectory -Force
$binary = Join-Path (Join-Path $toolDirectory $asset) 'cargo-audit.exe'
$lockfile = Join-Path $PSScriptRoot '../src-tauri/Cargo.lock'
$auditArguments = @('audit', '--file', $lockfile)
if ($Json) { $auditArguments += '--json' }
& $binary @auditArguments
exit $LASTEXITCODE

# ttst installer for Windows — https://github.com/SabhyaAggarwal/ttst
#
#   irm https://raw.githubusercontent.com/SabhyaAggarwal/ttst/main/install.ps1 | iex
#
# Options (env vars): $env:TTST_VERSION = "v0.1.0"; $env:TTST_INSTALL_DIR = "C:\tools\ttst"

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest is very slow with the progress bar
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = 'SabhyaAggarwal/ttst'
$Version = if ($env:TTST_VERSION) { $env:TTST_VERSION } else { 'latest' }
$InstallDir = if ($env:TTST_INSTALL_DIR) { $env:TTST_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\ttst' }

$arch = $env:PROCESSOR_ARCHITECTURE
if ($env:PROCESSOR_ARCHITEW6432) { $arch = $env:PROCESSOR_ARCHITEW6432 }
switch ($arch) {
    'AMD64' { $target = 'x86_64-pc-windows-msvc' }
    'ARM64' { $target = 'aarch64-pc-windows-msvc' }
    default { throw "Unsupported architecture: $arch" }
}

$base = if ($Version -eq 'latest') { "https://github.com/$Repo/releases/latest/download" }
        else { "https://github.com/$Repo/releases/download/$Version" }
$asset = "ttst-$target.zip"

Write-Host ''
Write-Host '  ttst ' -NoNewline -ForegroundColor White
Write-Host '- terminal typing test' -ForegroundColor DarkGray
Write-Host ''
Write-Host "> platform: $target" -ForegroundColor Yellow
Write-Host "> downloading $asset ($Version)" -ForegroundColor Yellow

$tmp = Join-Path ([IO.Path]::GetTempPath()) ("ttst-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    $zip = Join-Path $tmp $asset
    Invoke-WebRequest -UseBasicParsing -Uri "$base/$asset" -OutFile $zip

    $sumFile = Join-Path $tmp "$asset.sha256"
    $haveSum = $true
    try { Invoke-WebRequest -UseBasicParsing -Uri "$base/$asset.sha256" -OutFile $sumFile } catch { $haveSum = $false }
    if ($haveSum) {
        $expected = ((Get-Content $sumFile -Raw).Trim() -split '\s+')[0].ToLower()
        $actual = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
        if ($expected -ne $actual) { throw "checksum mismatch for $asset" }
        Write-Host 'v checksum verified' -ForegroundColor Green
    }

    Expand-Archive -Path $zip -DestinationPath $tmp -Force
    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    Copy-Item (Join-Path $tmp 'ttst.exe') (Join-Path $InstallDir 'ttst.exe') -Force
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$exe = Join-Path $InstallDir 'ttst.exe'
$ver = & $exe --version
Write-Host "v installed $ver to $exe" -ForegroundColor Green

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not (($userPath -split ';') -contains $InstallDir)) {
    $newPath = if ($userPath) { "$userPath;$InstallDir" } else { $InstallDir }
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
    $env:Path = "$env:Path;$InstallDir"
    Write-Host "v added $InstallDir to your PATH (open a new terminal if 'ttst' isn't found)" -ForegroundColor Green
}

Write-Host ''
Write-Host '  run ttst to start  -  ttst --help for options'
Write-Host ''

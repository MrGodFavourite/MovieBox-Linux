# MovieBox-Linux installer for Windows (PowerShell 5.1+)
#   irm https://raw.githubusercontent.com/MrGodFavourite/MovieBox-Linux/main/install.ps1 | iex
$ErrorActionPreference = "Stop"
$Repo   = "MrGodFavourite/MovieBox-Linux"
$Asset  = "moviebox-tui-torrent-windows-x86_64.exe"
$Bin    = "moviebox-tui-torrent.exe"
$Dir    = Join-Path $env:LOCALAPPDATA "Programs\moviebox-tui-torrent"
$Base   = "https://github.com/$Repo/releases/latest/download"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

if (-not [Environment]::Is64BitOperatingSystem) { throw "64-bit Windows is required." }

$tmp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "-> Downloading $Asset"
    Invoke-WebRequest "$Base/$Asset" -OutFile (Join-Path $tmp $Asset) -UseBasicParsing

    try {
        Invoke-WebRequest "$Base/SHA256SUMS" -OutFile (Join-Path $tmp "SHA256SUMS") -UseBasicParsing
        $line = Get-Content (Join-Path $tmp "SHA256SUMS") | Where-Object { $_ -match [regex]::Escape($Asset) } | Select-Object -First 1
        if ($line) {
            $expected = ($line -split "\s+")[0].ToLower()
            $actual = (Get-FileHash (Join-Path $tmp $Asset) -Algorithm SHA256).Hash.ToLower()
            if ($expected -ne $actual) { throw "Checksum mismatch, aborting." }
            Write-Host "OK SHA256 verified"
        }
    } catch [System.Net.WebException] { Write-Host "(no checksum published, skipping)" }

    New-Item -ItemType Directory -Force -Path $Dir | Out-Null
    Copy-Item (Join-Path $tmp $Asset) (Join-Path $Dir $Bin) -Force
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if (($userPath -split ";") -notcontains $Dir) {
    [Environment]::SetEnvironmentVariable("Path", "$userPath;$Dir", "User")
    Write-Host "OK Added $Dir to your PATH (open a new terminal)"
}
Write-Host ""
Write-Host "Installed. Open Windows Terminal and run: moviebox-tui-torrent"
Write-Host "Install mpv or VLC if you have no player: winget install mpv"

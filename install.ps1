$ErrorActionPreference = "Stop"

$Repo = "shogoisaji/agent-mod-manager"
$BinaryName = "amm.exe"

# Detect Architecture
$Arch = $env:PROCESSOR_ARCHITECTURE
if ($Arch -eq "AMD64") {
    $AssetArch = "amd64"
} else {
    Write-Error "Unsupported Architecture: $Arch"
    exit 1
}

$AssetName = "amm-windows-${AssetArch}.exe"
$DownloadUrl = "https://github.com/$Repo/releases/latest/download/$AssetName"

# Determine Install Directory (User's Local AppData bin or Cargo bin)
$InstallDir = "$env:LOCALAPPDATA\agent-mod-manager\bin"
if (!(Test-Path $InstallDir)) {
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
}

$DestPath = Join-Path $InstallDir $BinaryName

Write-Host "Downloading $AssetName..."
Invoke-WebRequest -Uri $DownloadUrl -OutFile $DestPath

Write-Host "Installed to $DestPath"

# Check PATH
if ($env:PATH -notlike "*$InstallDir*") {
    Write-Warning "Adding $InstallDir to user PATH..."
    [Environment]::SetEnvironmentVariable("Path", $env:Path + ";$InstallDir", [EnvironmentVariableTarget]::User)
    $env:PATH += ";$InstallDir"
    Write-Host "PATH updated. You may need to restart your terminal."
}

Write-Host "Successfully installed!"
Write-Host "Run 'amm' to start."

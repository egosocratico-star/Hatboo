# Install or update the Hatboo CLI on Windows from GitHub Releases.
#
#   $env:GITHUB_TOKEN = "..."   # the release repository is private
#   ./scripts/install.ps1
#
# Optional:
#   $env:HATBOO_VERSION       tag to install (default: latest release)
#   $env:HATBOO_INSTALL_DIR   directory to install into (default: %LOCALAPPDATA%\Hatboo\bin)
param(
    [string]$InstallDir = $(if ($env:HATBOO_INSTALL_DIR) { $env:HATBOO_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Hatboo\bin" })
)

$ErrorActionPreference = "Stop"
$repo = "egosocratico-star/Hatboo"
$asset = "hatboo-x86_64-pc-windows-msvc.zip"
$token = if ($env:GITHUB_TOKEN) { $env:GITHUB_TOKEN } elseif ($env:GH_TOKEN) { $env:GH_TOKEN } else { $null }

if (-not $token) {
    throw "Set GITHUB_TOKEN (or GH_TOKEN): the release repository is private."
}

$headers = @{
    Authorization          = "Bearer $token"
    Accept                 = "application/vnd.github+json"
    "X-GitHub-Api-Version" = "2022-11-28"
}

$releaseUrl = if ($env:HATBOO_VERSION) {
    "https://api.github.com/repos/$repo/releases/tags/$($env:HATBOO_VERSION)"
} else {
    "https://api.github.com/repos/$repo/releases/latest"
}

$release = Invoke-RestMethod -Uri $releaseUrl -Headers $headers
$assetInfo = $release.assets | Where-Object { $_.name -eq $asset } | Select-Object -First 1
if (-not $assetInfo) {
    throw "Release $($release.tag_name) does not contain $asset"
}

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("hatboo-install-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    $archive = Join-Path $tmp $asset
    $downloadHeaders = $headers.Clone()
    $downloadHeaders.Accept = "application/octet-stream"
    Invoke-WebRequest -Uri $assetInfo.url -Headers $downloadHeaders -OutFile $archive

    $sumInfo = $release.assets | Where-Object { $_.name -eq "$asset.sha256" } | Select-Object -First 1
    if ($sumInfo) {
        $sumFile = Join-Path $tmp "$asset.sha256"
        Invoke-WebRequest -Uri $sumInfo.url -Headers $downloadHeaders -OutFile $sumFile
        $expected = (Get-Content $sumFile -Raw).Split(" ")[0].Trim().ToLower()
        $actual = (Get-FileHash -Algorithm SHA256 $archive).Hash.ToLower()
        if ($expected -ne $actual) {
            throw "SHA-256 mismatch: expected $expected, got $actual"
        }
        Write-Host "Checksum verified."
    } else {
        Write-Warning "No checksum published for $asset."
    }

    Expand-Archive -Path $archive -DestinationPath $tmp -Force
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item (Join-Path $tmp "hatboo.exe") (Join-Path $InstallDir "hatboo.exe") -Force
    Write-Host "Installed Hatboo $($release.tag_name) to $InstallDir\hatboo.exe"
    if (-not (($env:PATH -split ";") -contains $InstallDir)) {
        Write-Host "Add $InstallDir to PATH to run it."
    }
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

# Install or update the Hatboo CLI on Windows from GitHub Releases.
#
#   irm https://github.com/egosocratico-star/Hatboo/releases/latest/download/install.ps1 | iex
#
# or, from a checkout:
#
#   ./scripts/install.ps1
#
# Optional:
#   -InstallDir <path>       install directory (default: %LOCALAPPDATA%\Hatboo\bin)
#   -NoPath                  do not add the install directory to the user PATH
#   $env:HATBOO_VERSION      tag to install (default: latest release)
#   $env:GITHUB_TOKEN        or GH_TOKEN: only raises the GitHub API rate limit
param(
    [string]$InstallDir = $(if ($env:HATBOO_INSTALL_DIR) { $env:HATBOO_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Hatboo\bin" }),
    [switch]$NoPath
)

$ErrorActionPreference = "Stop"
$repo = "egosocratico-star/Hatboo"
$asset = "hatboo-x86_64-pc-windows-msvc.zip"
$token = if ($env:GITHUB_TOKEN) { $env:GITHUB_TOKEN } elseif ($env:GH_TOKEN) { $env:GH_TOKEN } else { $null }

$headers = @{
    Accept                 = "application/vnd.github+json"
    "X-GitHub-Api-Version" = "2022-11-28"
}
if ($token) {
    $headers.Authorization = "Bearer $token"
}

$releaseUrl = if ($env:HATBOO_VERSION) {
    "https://api.github.com/repos/$repo/releases/tags/$($env:HATBOO_VERSION)"
} else {
    "https://api.github.com/repos/$repo/releases/latest"
}

Write-Host "Looking up the latest Hatboo release..."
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
    Write-Host "Downloading Hatboo $($release.tag_name)..."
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
    $binary = Join-Path $InstallDir "hatboo.exe"
    Copy-Item (Join-Path $tmp "hatboo.exe") $binary -Force
    Write-Host "Installed Hatboo $($release.tag_name) to $binary"

    if (-not $NoPath) {
        $userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
        $entries = @($userPath -split ";" | Where-Object { $_ })
        if ($entries -notcontains $InstallDir) {
            $newPath = (@($InstallDir) + $entries) -join ";"
            [Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
            Write-Host "Added $InstallDir to your user PATH (open a new terminal to use it)."
        }
        if (($env:PATH -split ";") -notcontains $InstallDir) {
            $env:PATH = "$InstallDir;$env:PATH"
        }
    }

    $other = Get-Command hatboo -ErrorAction SilentlyContinue |
        Where-Object { $_.Source -and $_.Source -ne $binary } |
        Select-Object -First 1
    if ($other) {
        Write-Warning "Another 'hatboo' was found at $($other.Source) and may take precedence. Remove it or reorder your PATH."
    }

    Write-Host ""
    Write-Host "Next steps:" -ForegroundColor Cyan
    Write-Host "  hatboo configure    # choose a provider and model"
    Write-Host "  hatboo doctor       # check the setup"
    Write-Host "  hatboo session      # start working"
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

# project-init-tool / pit Windows 一键安装脚本
#
# 用法（PowerShell）:
#   irm https://raw.githubusercontent.com/EzraX21/project_init_tool/main/install.ps1 | iex
#
# 可选环境变量:
#   PIT_VERSION=0.1.0      安装指定版本（默认 latest）
#   PIT_INSTALL_DIR=C:\path 指定安装目录
#   PIT_BASE_URL=url       覆盖下载地址（镜像或本地测试）
#   PIT_REPO=owner/repo    覆盖仓库

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Repo = if ($env:PIT_REPO) { $env:PIT_REPO } else { "EzraX21/project_init_tool" }
$Version = if ($env:PIT_VERSION) { $env:PIT_VERSION } else { "latest" }
$InstallDir = if ($env:PIT_INSTALL_DIR) {
    $env:PIT_INSTALL_DIR
} elseif ($env:LOCALAPPDATA) {
    Join-Path $env:LOCALAPPDATA "project-init-tool\bin"
} else {
    Join-Path $HOME ".local\bin"
}
$Target = "x86_64-pc-windows-msvc"

if ($env:PROCESSOR_ARCHITECTURE -ne "AMD64") {
    throw "目前只提供 x86_64 Windows 构建，当前架构: $env:PROCESSOR_ARCHITECTURE"
}

if ($env:PIT_BASE_URL) {
    $BaseUrl = $env:PIT_BASE_URL
} elseif ($Version -eq "latest") {
    $BaseUrl = "https://github.com/$Repo/releases/latest/download"
} else {
    $Tag = $Version
    if (-not $Tag.StartsWith("v")) { $Tag = "v$Tag" }
    $BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
}

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$Tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("pit-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $Tmp | Out-Null

try {
    Write-Host "获取校验文件: $BaseUrl/SHA256SUMS"
    $Sums = (Invoke-WebRequest -UseBasicParsing "$BaseUrl/SHA256SUMS").Content

    $Archive = $null
    $Expected = $null
    foreach ($line in ($Sums -split "`r?`n")) {
        if ([string]::IsNullOrWhiteSpace($line)) { continue }
        $parts = $line -split '\s+'
        if ($parts.Count -lt 2) { continue }
        $name = $parts[1].TrimStart('*')
        if ($name.EndsWith("-$Target.zip")) {
            $Archive = $name
            $Expected = $parts[0]
            break
        }
    }
    if (-not $Archive) {
        throw "SHA256SUMS 中没有找到 $Target 的压缩包"
    }

    Write-Host "下载 $Archive"
    $Zip = Join-Path $Tmp $Archive
    Invoke-WebRequest -UseBasicParsing "$BaseUrl/$Archive" -OutFile $Zip

    $Actual = (Get-FileHash -Algorithm SHA256 -Path $Zip).Hash.ToLower()
    if ($Expected.ToLower() -ne $Actual) {
        throw "SHA256 校验失败: $Archive"
    }
    Write-Host "校验通过"

    $Extract = Join-Path $Tmp "extract"
    Expand-Archive -Path $Zip -DestinationPath $Extract -Force

    $Exe = Get-ChildItem -Path $Extract -Recurse -Filter "project-init-tool.exe" |
        Select-Object -First 1
    if (-not $Exe) {
        throw "压缩包内没有找到 project-init-tool.exe"
    }
    $SrcDir = $Exe.Directory.FullName

    foreach ($bin in @("project-init-tool", "pit")) {
        $source = Join-Path $SrcDir "$bin.exe"
        if (Test-Path $source) {
            Copy-Item $source (Join-Path $InstallDir "$bin.exe") -Force
            Write-Host "已安装 $InstallDir\$bin.exe"
        }
    }

    & (Join-Path $InstallDir "project-init-tool.exe") --version | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "安装后无法运行: $LASTEXITCODE"
    }

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $Parts = @()
    if ($UserPath) { $Parts = $UserPath -split ';' | Where-Object { $_ } }
    if ($Parts -notcontains $InstallDir) {
        $NewPath = if ($UserPath) { "$UserPath;$InstallDir" } else { $InstallDir }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "已将 $InstallDir 加入用户 PATH（新开终端生效）"
    }

    Write-Host ""
    Write-Host "安装完成。命令: project-init-tool（短命令: pit）"
} finally {
    Remove-Item -Recurse -Force $Tmp -ErrorAction SilentlyContinue
}

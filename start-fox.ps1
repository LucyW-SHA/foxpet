# 赤狐桌宠 · 开发期一键启动（快捷方式指向本脚本即可）
# 用法：
#   右键 → 使用 PowerShell 运行
#   或 powershell -ExecutionPolicy Bypass -File .\start-fox.ps1
#   加 -NoBuild 跳过编译，只启动已有 exe
param([switch]$NoBuild)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$exe = Join-Path $root 'app\src-tauri\target\release\foxpet.exe'

if (-not $NoBuild) {
    Push-Location $root
    try {
        cargo build --release --manifest-path app\src-tauri\Cargo.toml
        if ($LASTEXITCODE -ne 0) { throw "编译失败（cargo 退出码 $LASTEXITCODE）" }
    } finally {
        Pop-Location
    }
}

if (-not (Test-Path $exe)) { throw "找不到 $exe，请先去掉 -NoBuild 完整编译一次" }

# 单实例：若已有狐狸在跑，这条命令只会唤起它，不会开出第二只
Start-Process -FilePath $exe -WorkingDirectory (Split-Path -Parent $exe)
Write-Host "已启动：$exe" -ForegroundColor Green

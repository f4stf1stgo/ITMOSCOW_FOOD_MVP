# ============================================================
# verify-code.ps1 — проверка целостности кода (компиляция)
# Запуск: .\verify-code.ps1
# ============================================================

$ErrorActionPreference = "Continue"
Set-Location $PSScriptRoot

# --- 1. Без cargo проверять нечего ---
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "[FATAL] cargo не найден. Целостность кода проверить невозможно." -ForegroundColor Red
    Write-Host "        Установи Rust: https://win.rustup.rs/x86_64" -ForegroundColor Yellow
    Write-Host "        Затем перезапусти PowerShell и запусти скрипт снова." -ForegroundColor Yellow
    exit 2
}
Write-Host "cargo: $((cargo --version) -join ' ')" -ForegroundColor Cyan

# --- 2. Логи ---
$logDir = "verify-logs"
if (-not (Test-Path $logDir)) { New-Item -ItemType Directory $logDir | Out-Null }
Get-ChildItem $logDir -Filter *.log -ErrorAction SilentlyContinue | Remove-Item -Force

$results = @()
function RunStep {
    param([string]$Name, [string]$Cmd, [string]$Log)
    Write-Host ""
    Write-Host ">>> $Name" -ForegroundColor Cyan
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $out = & cmd /c "$Cmd 2>&1"
    $code = $LASTEXITCODE
    $sw.Stop()
    $out | Set-Content -Encoding utf8 (Join-Path $logDir $Log)
    $status = if ($code -eq 0) { "OK" } else { "FAIL" }
    $color  = if ($code -eq 0) { "Green" } else { "Red" }
    $secs   = [math]::Round($sw.Elapsed.TotalSeconds, 1)
    Write-Host "[$status] $Name  ($secs s)  -> $logDir\$Log" -ForegroundColor $color
    $script:results += [pscustomobject]@{ Name = $Name; Status = $status; Seconds = $secs; Log = $Log }
}

# --- 3. Манифесты (быстро, без сборки) ---
RunStep "cargo metadata (манифесты workspace)" `
    "cargo metadata --no-deps --format-version 1" `
    "01-metadata.log"

# --- 4. shared ---
RunStep "cargo check -p shared" `
    "cargo check -p shared" `
    "02-shared.log"

# --- 5. server: quota + тесты ---
RunStep "cargo test -p server quota" `
    "cargo test -p server quota" `
    "03-server-quota-test.log"

# --- 6. server: сборка целиком (заглушки должны компилироваться) ---
RunStep "cargo check -p server" `
    "cargo check -p server" `
    "04-server.log"

# --- 7. Клиенты (WASM) ---
foreach ($c in @("client-admin","client-student","client-kurator","client-qr")) {
    RunStep "cargo check -p $c --target wasm32-unknown-unknown" `
        "cargo check -p $c --target wasm32-unknown-unknown" `
        ("05-{0}.log" -f $c)
}

# --- 8. Summary ---
Write-Host ""
Write-Host "============================================" -ForegroundColor Cyan
Write-Host " SUMMARY" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan
$results | Format-Table Name, Status, Seconds, Log -AutoSize | Out-String | Write-Host

$fails = $results | Where-Object { $_.Status -eq "FAIL" }
if ($fails.Count -eq 0) {
    Write-Host "Целостность кода: OK (все проверки прошли)" -ForegroundColor Green
    exit 0
} else {
    Write-Host "Целостность кода: FAIL ($($fails.Count) из $($results.Count))" -ForegroundColor Red
    Write-Host ""
    Write-Host "Смотри логи в $logDir\:" -ForegroundColor Yellow
    $fails | ForEach-Object { Write-Host "  - $($_.Log)" -ForegroundColor Red }
    Write-Host ""
    Write-Host "Быстрый просмотр первой ошибки:" -ForegroundColor Yellow
    foreach ($f in $fails) {
        $log = Join-Path $logDir $f.Log
        if (Test-Path $log) {
            Write-Host ""
            Write-Host "--- $($f.Log) ---" -ForegroundColor Yellow
            Get-Content $log | Select-String -Pattern "^error" | Select-Object -First 5 | ForEach-Object {
                Write-Host $_.Line -ForegroundColor Red
            }
        }
    }
    exit 1
}

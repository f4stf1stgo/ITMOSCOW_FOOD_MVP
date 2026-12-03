# IT Food MVP — система автораспределения питания

Стек: Rust (Axum + sqlx + PostgreSQL) на бэкенде, Rust → WASM (Yew + Trunk) на клиентах.
Всё под Windows, сборка и запуск через PowerShell.

---

## 0. Требования

| Инструмент | Версия | Проверка |
|---|---|---|
| Windows | 10/11 | — |
| PowerShell | 5.1+ | `$PSVersionTable.PSVersion` |
| Rust (rustup) | 1.85+ | `rustc --version` |
| Docker Desktop | 4.x | `docker --version` |
| trunk | 0.21.4 | `trunk --version` |
| sqlx-cli | 0.8+ | `sqlx --version` |
| Git | любая | `git --version` |

Rust **stable**, edition 2021.

---

## 1. Установка инструментов (один раз)

### 1.1. Rust

Скачай и запусти: <https://win.rustup.rs/x86_64>

В установщике выбери `1) Proceed with standard installation`, Enter.
Установка занимает 3–5 минут (~700 МБ).

**Закрой и открой PowerShell заново** — PATH обновится только при старте терминала.

Проверка:

```powershell
rustc --version
cargo --version
rustup --version
cd C:\IT_FOOD_MVP
@'
# IT Food MVP — полный экскурс: все внешние утилиты, установка, запуск

Документ описывает **каждую внешнюю утилиту**, которая используется в проекте: что это, зачем нужна, откуда ставится, как проверить, что делать если её нет. Плюс пошаговый запуск с нуля на чистой Windows и troubleshooting.

Стек проекта: Rust (Axum + sqlx + PostgreSQL) на бэкенде, Rust → WASM (Yew + Trunk) на клиентах. Всё ставится и запускается под Windows + PowerShell.

---

## Часть I. Внешние утилиты — полный список

Ниже — **каждая утилита**, которая ставится отдельно (не крейт, не библиотека). Порядок — от базового к специфичному.

### 1. Windows 10/11 (x64)

- **Что:** операционная система.
- **Зачем:** целевая платформа проекта. x86 не поддерживается (Rust 1.85+ требует 64-бит).
- **Откуда:** уже стоит.
- **Проверка:**
  ```powershell
  [Environment]::Is64BitOperatingSystem
cd C:\IT_FOOD_MVP
@'
# ============================================================
# check.ps1 — проверка структуры и содержимого проекта
# Запуск: .\check.ps1
# ============================================================

$ErrorActionPreference = "Continue"
$root = $PSScriptRoot; if (-not $root) { $root = (Get-Location).Path }
Set-Location $root

$ok = 0; $fail = 0; $warn = 0; $fails = @()

function Ok   { param($m) Write-Host "[OK]   $m" -ForegroundColor Green;  $script:ok++ }
function Fail { param($m) Write-Host "[FAIL] $m" -ForegroundColor Red;    $script:fail++; $script:fails += $m }
function Warn { param($m) Write-Host "[WARN] $m" -ForegroundColor Yellow; $script:warn++ }
function Section { param($m) Write-Host ""; Write-Host "=== $m ===" -ForegroundColor Cyan }

function CheckTool {
    param([string]$Name, [string]$Cmd)
    if (Get-Command $Cmd -ErrorAction SilentlyContinue) {
        $ver = try { (& $Cmd --version 2>&1 | Select-Object -First 1) } catch { "installed" }
        Ok "$Name — $ver"
    } else { Fail "$Name — не найден" }
}

function CheckFile {
    param([string]$Path, [int]$MinSize = 1)
    if (-not (Test-Path $Path)) { Fail "$Path — отсутствует"; return }
    $sz = (Get-Item $Path).Length
    if ($sz -lt $MinSize) { Fail "$Path — размер $sz, ожидалось >= $MinSize"; return }
    Ok "$Path ($sz b)"
}

function CheckContent {
    param([string]$Path, [string]$Pattern, [string]$Label = "")
    if (-not $Label) { $Label = $Pattern }
    if (-not (Test-Path $Path)) { Fail "$Path — нет файла (проверка '$Label')"; return }
    $c = Get-Content $Path -Raw -ErrorAction SilentlyContinue
    if ($null -eq $c) { Fail "$Path — пустой (проверка '$Label')"; return }
    if ($c.IndexOf($Pattern) -ge 0) { Ok "$Path — '$Label'" }
    else { Fail "$Path — нет '$Label'" }
}

# ---------- 1. Внешние утилиты ----------
Section "1. Внешние утилиты"
CheckTool "rustc"  "rustc"
CheckTool "cargo"  "cargo"
CheckTool "rustup" "rustup"
CheckTool "trunk"  "trunk"
CheckTool "sqlx"   "sqlx"
CheckTool "docker" "docker"
CheckTool "git"    "git"

if (Get-Command docker -ErrorAction SilentlyContinue) {
    $dc = try { docker compose version 2>&1 | Select-Object -First 1 } catch { $null }
    if ($dc) { Ok "docker compose — $dc" } else { Fail "docker compose — не работает" }
}
if (Get-Command rustup -ErrorAction SilentlyContinue) {
    $t = rustup target list --installed 2>&1
    if ("$t" -match "wasm32-unknown-unknown") { Ok "wasm32-unknown-unknown target установлен" }
    else { Fail "wasm32-unknown-unknown target не установлен (rustup target add wasm32-unknown-unknown)" }
}

# ---------- 2. Корневые файлы ----------
Section "2. Корневые файлы"
CheckFile "Cargo.toml"         400
CheckFile "README.md"          5000
CheckFile "docker-compose.yml" 200
CheckFile ".gitignore"         10

# ---------- 3. shared/ ----------
Section "3. shared/"
CheckFile "shared/Cargo.toml"        150
CheckFile "shared/src/lib.rs"        20
CheckFile "shared/src/dto.rs"        800
CheckFile "shared/src/errors.rs"     500
CheckFile "shared/src/constants.rs"  150

# ---------- 4. server/ ----------
Section "4. server/"
CheckFile "server/Cargo.toml"          400
CheckFile "server/src/main.rs"         500
CheckFile "server/src/auth.rs"         10
CheckFile "server/src/rls.rs"          10
CheckFile "server/src/quota.rs"        800
CheckFile "server/src/qr.rs"           10
CheckFile "server/src/handlers/mod.rs" 50
foreach ($h in @("admin","auth","curator","integration","qr_check","student")) {
    CheckFile "server/src/handlers/$h.rs" 10
}
CheckFile "server/migrations/20240101000000_init.sql" 3000
CheckFile "server/migrations/20240101000001_rls.sql"  500
if (Test-Path "server/Dockerfile") { CheckFile "server/Dockerfile" 200 }
else { Warn "server/Dockerfile отсутствует (нужен для docker compose up, см. README §3.21)" }

# ---------- 5. Клиенты ----------
Section "5. Клиенты (файлы)"
foreach ($c in @("client-student","client-kurator","client-qr","client-admin")) {
    CheckFile "$c/Cargo.toml"   200
    CheckFile "$c/index.html"   100
    CheckFile "$c/Trunk.toml"   100
    CheckFile "$c/src/main.rs"  10
    CheckFile "$c/src/api.rs"   10
}

# ---------- 6. Workspace Cargo.toml ----------
Section "6. Workspace Cargo.toml"
CheckContent "Cargo.toml" "[workspace]"
CheckContent "Cargo.toml" "members = ["
foreach ($m in @('"shared"','"server"','"client-student"','"client-kurator"','"client-qr"','"client-admin"')) {
    CheckContent "Cargo.toml" $m
}
foreach ($d in @("chrono","uuid","thiserror","serde")) { CheckContent "Cargo.toml" $d }

# ---------- 7. shared/ содержимое ----------
Section "7. shared/ содержимое"
CheckContent "shared/src/lib.rs"       "pub mod dto;"
CheckContent "shared/src/lib.rs"       "pub mod errors;"
CheckContent "shared/src/lib.rs"       "pub mod constants;"
CheckContent "shared/src/dto.rs"       "struct Claims"
CheckContent "shared/src/dto.rs"       "enum VerifyQrResponse"
CheckContent "shared/src/dto.rs"       "struct QuestionnaireRequest"
CheckContent "shared/src/dto.rs"       "struct AttendanceRequest"
CheckContent "shared/src/errors.rs"    "struct ApiError"
CheckContent "shared/src/errors.rs"    "enum AppError"
CheckContent "shared/src/constants.rs" "QUOTA_45_45_10"
CheckContent "shared/src/constants.rs" "QUOTA_33_33_33"
CheckContent "shared/src/constants.rs" "TAG_STUDENT"
CheckContent "shared/src/constants.rs" "TAG_ADMIN"

# ---------- 8. server/ содержимое ----------
Section "8. server/ содержимое"
CheckContent "server/src/main.rs"  "struct AppState"
CheckContent "server/src/main.rs"  "tokio::main"
CheckContent "server/src/main.rs"  "TcpListener::bind"
CheckContent "server/src/main.rs"  "mod auth;"
CheckContent "server/src/main.rs"  "mod handlers;"
CheckContent "server/src/main.rs"  "mod quota;"
CheckContent "server/src/main.rs"  "mod rls;"
CheckContent "server/src/main.rs"  "mod qr;"
CheckContent "server/src/quota.rs" "pub fn largest_remainder"
CheckContent "server/src/quota.rs" "#[cfg(test)]"
CheckContent "server/src/quota.rs" "sums_to_total_45_45_10"
CheckContent "server/src/quota.rs" "sums_to_total_33_33_33"
CheckContent "server/src/handlers/mod.rs" "pub mod admin;"
CheckContent "server/src/handlers/mod.rs" "pub mod auth;"
CheckContent "server/src/handlers/mod.rs" "pub mod curator;"
CheckContent "server/src/handlers/mod.rs" "pub mod student;"
CheckContent "server/src/handlers/mod.rs" "pub mod qr_check;"
CheckContent "server/src/handlers/mod.rs" "pub mod integration;"

# ---------- 9. Миграции ----------
Section "9. Миграции"
$init = "server/migrations/20240101000000_init.sql"
foreach ($t in @("CREATE TABLE users","CREATE TABLE streams","CREATE TABLE groups",
                 "CREATE TABLE questionnaire_responses","CREATE TABLE attendance_records",
                 "CREATE TABLE dishes","CREATE TABLE menu_repository",
                 "CREATE TABLE distribution_rules","CREATE TABLE distribution_runs",
                 "CREATE TABLE ration_assignments","CREATE TABLE assignment_items",
                 "CREATE TABLE qr_tokens","CREATE TABLE containers","CREATE TABLE container_logs",
                 "CREATE TABLE curator_confirmations","CREATE TABLE curator_streams")) {
    CheckContent $init $t
}
CheckContent $init "deny_write"
CheckContent $init "trg_container_logs_no_update"
CheckContent $init "trg_container_logs_no_delete"
CheckContent $init "idx_qr_hash"
CheckContent $init "idx_qr_valid_date"

$rls = "server/migrations/20240101000001_rls.sql"
CheckContent $rls "app_runtime"
CheckContent $rls "NOBYPASSRLS"
CheckContent $rls "ROW LEVEL SECURITY"
CheckContent $rls "student_own_assignments"
CheckContent $rls "student_own_qr"
CheckContent $rls "staff_see_all_qr"

# ---------- 10. Trunk.toml клиентов ----------
Section "10. Trunk.toml — public_url/port"
$trunks = @(
    @{ P = "client-student/Trunk.toml"; Url = "/student/"; Port = 8081 },
    @{ P = "client-kurator/Trunk.toml"; Url = "/kurator/"; Port = 8082 },
    @{ P = "client-qr/Trunk.toml";      Url = "/qr/";      Port = 8083 },
    @{ P = "client-admin/Trunk.toml";   Url = "/admin/";   Port = 8084 }
)
foreach ($t in $trunks) {
    CheckContent $t.P $t.Url
    CheckContent $t.P "port = $($t.Port)"
    CheckContent $t.P 'backend = "http://127.0.0.1:3000/api/"'
}

# ---------- 11. Cargo.toml клиентов ----------
Section "11. Cargo.toml — name"
CheckContent "client-student/Cargo.toml" 'name = "client-student"'
CheckContent "client-kurator/Cargo.toml" 'name = "client-kurator"'
CheckContent "client-qr/Cargo.toml"      'name = "client-qr"'
CheckContent "client-admin/Cargo.toml"   'name = "client-admin"'

# ---------- 12. Клиенты main.rs / api.rs ----------
Section "12. Клиенты — main.rs / api.rs"
CheckContent "client-admin/src/main.rs" "mod api;"
CheckContent "client-admin/src/main.rs" "function_component(App)"
CheckContent "client-admin/src/main.rs" "function_component(Login)"
CheckContent "client-admin/src/main.rs" "function_component(Containers)"
CheckContent "client-admin/src/api.rs"  "pub async fn containers"
CheckContent "client-admin/src/api.rs"  "pub async fn container_logs"
CheckContent "client-student/src/main.rs" "function_component(App)"
CheckContent "client-kurator/src/main.rs" "function_component(App)"
CheckContent "client-qr/src/main.rs"      "function_component(App)"

# ---------- 13. .gitignore ----------
Section "13. .gitignore"
CheckContent ".gitignore" "/target"
CheckContent ".gitignore" "/dist"
CheckContent ".gitignore" ".env"

# ---------- 14. README ----------
Section "14. README — секции"
foreach ($s in @("Часть I","Часть II","Часть III","Часть IV","Часть V",
                 "Часть VI","Часть VII","Часть VIII","Часть IX","Часть X")) {
    CheckContent "README.md" $s
}
foreach ($k in @("rustup target add wasm32-unknown-unknown",
                 "cargo install trunk",
                 "cargo install sqlx-cli",
                 "docker compose up -d postgres",
                 "sqlx migrate run",
                 "MSVC",
                 "wasm-bindgen")) {
    CheckContent "README.md" $k
}

# ---------- 15. Git ----------
Section "15. Git"
if (Test-Path ".git") { Ok ".git — репозиторий инициализирован" }
else { Warn ".git отсутствует (не обязательно на этом шаге)" }

# ---------- Summary ----------
Write-Host ""
Write-Host "============================================" -ForegroundColor Cyan
Write-Host "ИТОГ: OK=$ok  FAIL=$fail  WARN=$warn" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan

if ($fail -gt 0) {
    Write-Host ""
    Write-Host "ПРОБЛЕМЫ ($fail):" -ForegroundColor Red
    $fails | ForEach-Object { Write-Host "  - $_" -ForegroundColor Red }
} else {
    Write-Host ""
    Write-Host "Все проверки пройдены." -ForegroundColor Green
}

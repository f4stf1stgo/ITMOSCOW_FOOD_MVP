# README-LOGIC — как работает код

## 1. Общая картина
Rust-workspace из 6 крейтов: shared, server, client-student, client-kurator, client-qr, client-admin. Клиенты — Yew→WASM. Сервер — Axum + sqlx + PostgreSQL.

## 2. Поток запроса
Браузер → fetch с Authorization: Bearer <jwt> → Axum → tag_guard → handler → begin_tenant (RLS) → SQL → JSON.

Роуты: /api/auth/login (без JWT), /api/integration/* (x-service-token), /api/me/* (tag=student), /api/curator/* (tag=kurator_user), /api/verify-qr (tag=qr_check), /api/admin/* (tag=admin).

## 3. JWT
shared::dto::Claims { sub: Uuid, tag: String, exp: usize }. HS256, TTL 12ч. Логин — POST /api/auth/login ищет users.external_id.

auth::tag_guard — middleware. Проверяет токен → по префиксу пути требует tag → не совпал → 403 wrong_tag → кладёт Claims в Extension.

## 4. RLS
Миграция 20240101000001_rls.sql включает RLS на ration_assignments и qr_tokens. Студент видит только свои строки, qr_check/admin — все.

rls::begin_tenant выставляет SET LOCAL app.user_id и app.user_tag в начале каждой транзакции.

## 5. Квоты — largest_remainder
server/src/quota.rs. Метод наибольших остатков. Пример N=10, w=[0.45,0.45,0.10]: floor [4,4,1] сумма 9, остатки [0.5,0.5,0.0], раздать 1 место → [5,4,1], сумма 10.

Свойства (тесты на N=1..199): сумма == N, отклонение ≤ 1, детерминизм.

## 6. Источник правды — distribution_rules
Таблица distribution_rules (id, name, rules JSONB, active BOOL). Инвариант: активно не более одного. set_rules в одной транзакции: UPDATE active=false для старых, INSERT нового active=true.

Все читатели (run_distribution, curator::runs) используют load_or_create_active — одинаковые квоты у админа и куратора.

## 7. Аллергии — жёсткий фильтр
Три уровня: run_distribution (фильтр при выборе блюд), curator::adjust (403 allergen_conflict), qr_check::verify (отказ выдачи).

## 8. Предпочтения — мягкие веса
questionnaire: liked(+1), disliked(−1). Влияет только на сортировку, не перебивает аллергии и квоты.

## 9. QR
daily_key = HMAC(master, date). Payload: assignment_id:date:jti:exp|HMAC. Без ПДн. Одноразовость: UPDATE qr_tokens SET used_at=now() WHERE used_at IS NULL. Транзакция verify: used_at, status='issued', INSERT container_logs — атомарно.

## 10. container_logs — append-only
Триггер deny_write() на UPDATE/DELETE. Даже admin не может править. Только INSERT.

## 11. Статус
Готово: shared, quota+тесты, миграции, tag_guard, begin_tenant, login, admin::{set_rules,get_rules,run_distribution}, curator::{streams,runs}, client-admin (Rules/Run/Containers).
TODO: handlers/student, handlers/qr_check, handlers/integration, qr.rs, curator::adjust, client-student/kurator/qr.

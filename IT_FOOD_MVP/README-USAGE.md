# README-USAGE — как пользоваться

## 1. Что поднять
cd C:\IT_FOOD_MVP
docker compose up -d postgres
Start-Sleep -Seconds 15
$env:DATABASE_URL = "postgres://admin:admin@localhost/shara"
sqlx migrate run --source server/migrations
$env:DATABASE_ADMIN_URL = "postgres://admin:admin@localhost/shara"
$env:DATABASE_APP_URL   = "postgres://app_runtime@localhost/shara"
$env:JWT_SECRET         = "dev-jwt"
$env:QR_MASTER_KEY      = "dev-qr"
$env:SERVICE_TOKEN      = "dev-service"
cargo run -p server

В логах: listening on 0.0.0.0:3000.

## 2. Клиенты (4 окна)
cd C:\IT_FOOD_MVP\client-student; trunk serve --port 8081
cd C:\IT_FOOD_MVP\client-kurator; trunk serve --port 8082
cd C:\IT_FOOD_MVP\client-qr;      trunk serve --port 8083
cd C:\IT_FOOD_MVP\client-admin;   trunk serve --port 8084

Студент: http://localhost:8081/student/
Куратор: http://localhost:8082/kurator/
Проверяющий: http://localhost:8083/qr/
Админ: http://localhost:8084/admin/

Первая сборка — 3-10 минут. Камера работает только на localhost или HTTPS.

## 3. Тестовые данные
docker compose exec postgres psql -U admin -d shara

INSERT INTO streams (id, name) VALUES ('11111111-1111-1111-1111-111111111111','Поток 1');
INSERT INTO groups (id, stream_id, name) VALUES ('22222222-2222-2222-2222-222222222222','11111111-1111-1111-1111-111111111111','Группа А');
INSERT INTO shifts (id, name) VALUES ('33333333-3333-3333-3333-333333333333','Первая');
INSERT INTO users (external_id, full_name, tag, shift_id) VALUES
  ('admin','Админ','admin','33333333-3333-3333-3333-333333333333'),
  ('kurator1','Куратор','kurator_user','33333333-3333-3333-3333-333333333333'),
  ('qr1','Проверка','qr_check','33333333-3333-3333-3333-333333333333'),
  ('stud1','Иванов','student','33333333-3333-3333-3333-333333333333'),
  ('stud2','Петров','student','33333333-3333-3333-3333-333333333333');
INSERT INTO curator_streams (user_id, stream_id) SELECT id,'11111111-1111-1111-1111-111111111111' FROM users WHERE external_id='kurator1';
INSERT INTO student_groups (student_id, group_id, is_primary) SELECT id,'22222222-2222-2222-2222-222222222222',true FROM users WHERE external_id IN ('stud1','stud2');
INSERT INTO attendance_records (student_id, attendance_date, group_id, status) SELECT id, CURRENT_DATE, '22222222-2222-2222-2222-222222222222','present' FROM users WHERE external_id IN ('stud1','stud2');
\q

## 4. Админ (/admin/)
Вход: external_id = admin.
Правила: три поля весов + пресеты 45/45/10 и 33/33/33. Сохранить → старые active=false, новое active=true в одной транзакции. Ошибки валидации → 400 validation.
Распределение: дата + stream_id (11111111-1111-1111-1111-111111111111) → Запустить. Ответ: {"quotas":[1,1,0],"total_present":2,"weights":[0.45,0.45,0.10]}. Сумма quotas == total_present всегда.
Контейнеры: дата → Загрузить (заглушка).

## 5. Куратор (/kurator/)
Вход: external_id = kurator1. Дата + stream_id → Загрузить. Те же weights и quotas, что админ видел при запуске. Не может смотреть чужие потоки. Не может менять правило.

## 6. Студент (/student/)
Вход: stud1 или stud2. Рацион на сегодня. Если нет в attendance — «Сегодня вас нет в шараге». Кнопка «Показать QR» → полноэкранный QR + таймер. История — только свои выдачи (RLS). Опросник — аллергии + 2 liked + 1 disliked.

## 7. Проверяющий (/qr/)
Вход: qr1. Камера через getUserMedia. Скан QR → POST /api/verify-qr. Успех: ФИО, группа, состав, смена, контейнер + кнопка Подтвердить. Ошибки: already_used, expired, outside_window, not_present, allergen_conflict, wrong_tag. Проверяющий не правит списки.

## 8. Проверка через curl
$t = (Invoke-RestMethod -Method POST -Uri http://localhost:3000/api/auth/login -ContentType "application/json" -Body '{"external_id":"admin"}').token
Invoke-RestMethod -Uri http://localhost:3000/api/admin/distribution-rules -Headers @{Authorization="Bearer $t"}
Invoke-RestMethod -Method POST -Uri http://localhost:3000/api/admin/distribution-rules -Headers @{Authorization="Bearer $t"} -ContentType "application/json" -Body '{"name":"60/30/10","weights":[0.6,0.3,0.1]}'
Invoke-RestMethod -Method POST -Uri http://localhost:3000/api/admin/distribution/run -Headers @{Authorization="Bearer $t"} -ContentType "application/json" -Body '{"date":"2026-12-03","stream_id":"11111111-1111-1111-1111-111111111111"}'
$k = (Invoke-RestMethod -Method POST -Uri http://localhost:3000/api/auth/login -ContentType "application/json" -Body '{"external_id":"kurator1"}').token
Invoke-RestMethod -Uri "http://localhost:3000/api/curator/runs?date=2026-12-03&stream_id=11111111-1111-1111-1111-111111111111" -Headers @{Authorization="Bearer $k"}

## 9. Проверка смены правил
1. Админ: Правила → 0.45/0.45/0.10 → Сохранить
2. Распределение → quotas=[1,1,0]
3. Правила → 0.9/0.05/0.05 → Сохранить
4. Распределение → quotas=[2,0,0]
5. Куратор → Загрузить → weights=[0.9,0.05,0.05], quotas=[2,0,0]

## 10. Остановка
docker compose stop      # данные сохраняются
docker compose down      # удалить контейнеры
docker compose down -v   # удалить и данные
Ctrl+C в окнах trunk и cargo run.

## 11. Проблемы
неверный ID → добавить user через psql
403 на /api/admin → логиниться под admin
curator/runs пусто → INSERT curator_streams
total_present=0 → INSERT attendance_records
validation при сохранении → проверить веса
белый экран 8081 → первая сборка trunk ещё идёт
камера не работает → нужен localhost или HTTPS

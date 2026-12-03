DO $$
BEGIN
   IF NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'app_runtime') THEN
      CREATE ROLE app_runtime NOLOGIN NOBYPASSRLS;
   END IF;
END
$$;

GRANT USAGE ON SCHEMA public TO app_runtime;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO app_runtime;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO app_runtime;

ALTER TABLE ration_assignments ENABLE ROW LEVEL SECURITY;
ALTER TABLE ration_assignments FORCE ROW LEVEL SECURITY;
ALTER TABLE qr_tokens ENABLE ROW LEVEL SECURITY;
ALTER TABLE qr_tokens FORCE ROW LEVEL SECURITY;

CREATE POLICY student_own_assignments ON ration_assignments
    FOR ALL TO app_runtime
    USING (
        student_id = current_setting('app.user_id', true)::uuid
        AND current_setting('app.user_tag', true) = 'student'
    );

CREATE POLICY student_own_qr ON qr_tokens
    FOR ALL TO app_runtime
    USING (
        current_setting('app.user_tag', true) = 'student'
        AND assignment_id IN (
            SELECT id FROM ration_assignments
            WHERE student_id = current_setting('app.user_id', true)::uuid
        )
    );

CREATE POLICY staff_see_all_qr ON qr_tokens
    FOR ALL TO app_runtime
    USING (current_setting('app.user_tag', true) IN ('qr_check','admin'));

CREATE POLICY staff_see_all_assignments ON ration_assignments
    FOR ALL TO app_runtime
    USING (current_setting('app.user_tag', true) IN ('qr_check','admin'));

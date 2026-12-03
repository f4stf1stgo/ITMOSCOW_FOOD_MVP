CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    external_id TEXT UNIQUE NOT NULL,
    full_name TEXT NOT NULL,
    tag TEXT NOT NULL CHECK (tag IN ('student','kurator_user','qr_check','admin')),
    shift_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE streams (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), name TEXT NOT NULL);

CREATE TABLE groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    stream_id UUID NOT NULL REFERENCES streams(id),
    name TEXT NOT NULL
);

CREATE TABLE student_groups (
    student_id UUID REFERENCES users(id),
    group_id UUID REFERENCES groups(id),
    is_primary BOOLEAN NOT NULL DEFAULT true,
    PRIMARY KEY (student_id, group_id)
);

CREATE TABLE shifts (id UUID PRIMARY KEY DEFAULT gen_random_uuid(), name TEXT NOT NULL);

CREATE TABLE shift_windows (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    shift_id UUID NOT NULL REFERENCES shifts(id),
    window_date DATE NOT NULL,
    window_start TIMESTAMPTZ NOT NULL,
    window_end TIMESTAMPTZ NOT NULL
);

CREATE TABLE questionnaire_responses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id UUID NOT NULL REFERENCES users(id),
    allergies JSONB NOT NULL DEFAULT '[]',
    liked JSONB NOT NULL DEFAULT '[]',
    disliked JSONB NOT NULL DEFAULT '[]',
    active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE attendance_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id UUID NOT NULL REFERENCES users(id),
    attendance_date DATE NOT NULL,
    group_id UUID NOT NULL REFERENCES groups(id),
    status TEXT NOT NULL DEFAULT 'present',
    source TEXT NOT NULL DEFAULT 'integration',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_attendance_date_group ON attendance_records (attendance_date, group_id);

CREATE TABLE dishes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    allergens JSONB NOT NULL DEFAULT '[]',
    active BOOLEAN NOT NULL DEFAULT true
);

CREATE TABLE menu_repository (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    menu_date DATE NOT NULL,
    ration_category TEXT NOT NULL,
    dish_id UUID NOT NULL REFERENCES dishes(id),
    version INT NOT NULL DEFAULT 1,
    source TEXT,
    published BOOLEAN NOT NULL DEFAULT false,
    published_at TIMESTAMPTZ
);
CREATE INDEX idx_menu_date_published ON menu_repository (menu_date, published);

CREATE TABLE distribution_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    rules JSONB NOT NULL,
    active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE distribution_runs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    run_date DATE NOT NULL,
    stream_id UUID NOT NULL REFERENCES streams(id),
    rule_id UUID NOT NULL REFERENCES distribution_rules(id),
    status TEXT NOT NULL DEFAULT 'draft',
    auto_approved BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX idx_runs_date_stream ON distribution_runs (run_date, stream_id);

CREATE TABLE ration_assignments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    student_id UUID NOT NULL REFERENCES users(id),
    run_id UUID NOT NULL REFERENCES distribution_runs(id),
    assignment_date DATE NOT NULL,
    ration_category TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'planned',
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE assignment_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    assignment_id UUID NOT NULL REFERENCES ration_assignments(id),
    dish_id UUID NOT NULL REFERENCES dishes(id),
    quantity INT NOT NULL DEFAULT 1
);

CREATE TABLE qr_tokens (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    assignment_id UUID NOT NULL REFERENCES ration_assignments(id),
    token_hash TEXT NOT NULL,
    valid_date DATE NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    used_by UUID REFERENCES users(id)
);
CREATE INDEX idx_qr_hash ON qr_tokens (token_hash);
CREATE INDEX idx_qr_valid_date ON qr_tokens (valid_date);

CREATE TABLE containers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    shift_id UUID NOT NULL REFERENCES shifts(id),
    container_date DATE NOT NULL,
    label TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open'
);

CREATE TABLE container_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    container_id UUID NOT NULL REFERENCES containers(id),
    shift_id UUID NOT NULL REFERENCES shifts(id),
    container_date DATE NOT NULL,
    student_id UUID NOT NULL REFERENCES users(id),
    student_name TEXT NOT NULL,
    group_id UUID NOT NULL REFERENCES groups(id),
    group_name TEXT NOT NULL,
    assignment_id UUID NOT NULL REFERENCES ration_assignments(id),
    food JSONB NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    issued_by UUID NOT NULL REFERENCES users(id)
);
CREATE INDEX idx_container_logs_container_date ON container_logs (container_id, container_date);

-- append-only: запрет UPDATE/DELETE на container_logs
CREATE OR REPLACE FUNCTION deny_write() RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'container_logs is append-only';
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_container_logs_no_update
    BEFORE UPDATE ON container_logs
    FOR EACH ROW EXECUTE FUNCTION deny_write();

CREATE TRIGGER trg_container_logs_no_delete
    BEFORE DELETE ON container_logs
    FOR EACH ROW EXECUTE FUNCTION deny_write();

CREATE TABLE curator_confirmations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    run_id UUID NOT NULL REFERENCES distribution_runs(id),
    curator_id UUID NOT NULL REFERENCES users(id),
    notified_at TIMESTAMPTZ,
    confirmed_at TIMESTAMPTZ,
    status TEXT NOT NULL,
    adjustments JSONB NOT NULL DEFAULT '[]'
);

CREATE TABLE curator_streams (
    user_id UUID NOT NULL REFERENCES users(id),
    stream_id UUID NOT NULL REFERENCES streams(id),
    PRIMARY KEY (user_id, stream_id)
);

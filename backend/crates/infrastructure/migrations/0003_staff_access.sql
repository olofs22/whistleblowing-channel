-- Accounts have a single role. Disabling an account or changing its role
-- revokes its sessions and assignments, including across later reactivation.
CREATE TABLE staff_accounts (
    id uuid PRIMARY KEY,
    role text NOT NULL CHECK (role IN ('handler', 'administrator')),
    enabled boolean NOT NULL DEFAULT true
);

CREATE TABLE staff_sessions (
    token_hash bytea PRIMARY KEY CHECK (octet_length(token_hash) = 32),
    account_id uuid NOT NULL REFERENCES staff_accounts ON DELETE CASCADE,
    expires_at timestamptz NOT NULL
);
CREATE INDEX staff_sessions_account ON staff_sessions (account_id);

CREATE TABLE case_assignments (
    case_id uuid NOT NULL REFERENCES cases ON DELETE CASCADE,
    account_id uuid NOT NULL REFERENCES staff_accounts ON DELETE CASCADE,
    PRIMARY KEY (account_id, case_id)
);
CREATE INDEX case_assignments_case ON case_assignments (case_id);

CREATE FUNCTION revoke_staff_access() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM staff_sessions WHERE account_id = OLD.id;
    DELETE FROM case_assignments WHERE account_id = OLD.id;
    RETURN NEW;
END;
$$;

CREATE TRIGGER staff_access_changed
AFTER UPDATE ON staff_accounts FOR EACH ROW
WHEN (OLD.enabled IS DISTINCT FROM NEW.enabled OR OLD.role IS DISTINCT FROM NEW.role)
EXECUTE FUNCTION revoke_staff_access();

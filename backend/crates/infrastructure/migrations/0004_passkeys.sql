-- The operator provisions one short-lived invitation for a verified staff member.
CREATE TABLE staff_invitations (
    account_id uuid PRIMARY KEY REFERENCES staff_accounts ON DELETE CASCADE,
    token_hash bytea UNIQUE NOT NULL CHECK (octet_length(token_hash) = 32),
    expires_at timestamptz NOT NULL
);

CREATE TABLE staff_passkeys (
    account_id uuid PRIMARY KEY REFERENCES staff_accounts ON DELETE CASCADE,
    credential_id bytea UNIQUE NOT NULL,
    credential text NOT NULL,
    revision uuid UNIQUE NOT NULL
);

-- Changing access also invalidates pending ceremonies, even if the account is re-enabled.
CREATE FUNCTION revoke_staff_credentials() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM staff_invitations WHERE account_id = OLD.id;
    DELETE FROM staff_passkeys WHERE account_id = OLD.id;
    RETURN NEW;
END;
$$;

CREATE TRIGGER staff_credentials_changed
AFTER UPDATE ON staff_accounts FOR EACH ROW
WHEN (OLD.enabled IS DISTINCT FROM NEW.enabled OR OLD.role IS DISTINCT FROM NEW.role)
EXECUTE FUNCTION revoke_staff_credentials();

CREATE FUNCTION revoke_passkey_sessions() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    DELETE FROM staff_sessions WHERE account_id = OLD.account_id;
    RETURN OLD;
END;
$$;

CREATE TRIGGER passkey_removed AFTER DELETE ON staff_passkeys
FOR EACH ROW EXECUTE FUNCTION revoke_passkey_sessions();

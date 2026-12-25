CREATE TABLE cases (
    id uuid PRIMARY KEY,
    -- A date, not a time, because an exact time could help identify the reporter.
    received_on date NOT NULL,
    receipt_code_hash bytea NOT NULL UNIQUE CHECK (octet_length(receipt_code_hash) = 32)
);

-- Separate from the data they protect, so that backups of the keys can have a shorter lifetime (ADR 0004).
CREATE TABLE case_keys (
    case_id uuid PRIMARY KEY REFERENCES cases (id) ON DELETE CASCADE,
    encrypted_key bytea NOT NULL
);

-- Every bytea column holds a nonce followed by ciphertext.
CREATE TABLE reports (
    case_id uuid PRIMARY KEY REFERENCES cases (id) ON DELETE CASCADE,
    what_happened bytea NOT NULL,
    where_and_when bytea,
    reporter_identity bytea
);

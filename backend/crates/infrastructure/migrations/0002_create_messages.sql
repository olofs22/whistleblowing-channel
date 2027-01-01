CREATE TABLE messages (
    case_id uuid NOT NULL REFERENCES cases (id) ON DELETE CASCADE,
    -- Counts from 1 within each case. A shared sequence would reveal the order of messages between cases.
    number integer NOT NULL CHECK (number > 0),
    author text NOT NULL CHECK (author IN ('reporter', 'case_handler')),
    -- A date, not a time, because an exact time could help identify the reporter.
    sent_on date NOT NULL,
    -- A nonce followed by ciphertext.
    body bytea NOT NULL,
    PRIMARY KEY (case_id, number)
);

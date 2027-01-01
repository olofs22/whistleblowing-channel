-- An acknowledgement or feedback is the message itself, so the record cannot exist without it (ADR 0012).
-- The kind is part of the associated data of the body, so a changed kind makes the message unreadable.
ALTER TABLE messages
    ADD COLUMN kind text NOT NULL DEFAULT 'message' CHECK (kind IN ('message', 'acknowledgement', 'feedback')),
    ADD CHECK (author = 'case_handler' OR kind = 'message');

CREATE UNIQUE INDEX one_acknowledgement_per_case ON messages (case_id) WHERE kind = 'acknowledgement';

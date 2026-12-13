-- EmailSnap D1 schema. Metadata only: no email subject, body, attachment, OCR text or summary is stored.

CREATE TABLE IF NOT EXISTS users (
  uid        TEXT PRIMARY KEY,
  created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
  uid             TEXT PRIMARY KEY,
  pattern         TEXT    NOT NULL,
  include_summary INTEGER NOT NULL DEFAULT 1,
  updated_at      INTEGER NOT NULL
);

-- A verified address belongs to exactly one account.
CREATE TABLE IF NOT EXISTS senders (
  email       TEXT PRIMARY KEY,
  uid         TEXT    NOT NULL,
  verified_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS senders_uid ON senders(uid);

-- One-time verification codes: only an HMAC of the code is stored.
CREATE TABLE IF NOT EXISTS verify_codes (
  uid        TEXT    NOT NULL,
  email      TEXT    NOT NULL,
  code_hash  TEXT    NOT NULL,
  created_at INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  attempts   INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (uid, email)
);

-- Daily counters (processed emails per day, verification codes per day).
CREATE TABLE IF NOT EXISTS usage (
  uid   TEXT    NOT NULL,
  day   TEXT    NOT NULL,
  count INTEGER NOT NULL,
  PRIMARY KEY (uid, day)
);

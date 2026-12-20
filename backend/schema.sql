CREATE TABLE IF NOT EXISTS challenges (
  address TEXT PRIMARY KEY, message TEXT NOT NULL, expires BIGINT NOT NULL);
CREATE TABLE IF NOT EXISTS sessions (
  token TEXT PRIMARY KEY, address TEXT NOT NULL, expires BIGINT NOT NULL);
CREATE TABLE IF NOT EXISTS users (
  address TEXT PRIMARY KEY,
  display_name TEXT NOT NULL DEFAULT '',
  is_vendor BOOLEAN NOT NULL DEFAULT TRUE,
  is_organiser BOOLEAN NOT NULL DEFAULT TRUE);
-- Keyed by (id, organiser) so nobody can squat an id; the app trusts the row matching the chain.
CREATE TABLE IF NOT EXISTS events (
  on_chain_id INT NOT NULL,
  organiser TEXT NOT NULL,
  title TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  location TEXT NOT NULL DEFAULT '',
  category TEXT NOT NULL DEFAULT '',
  image_url TEXT NOT NULL DEFAULT '',
  event_time BIGINT NOT NULL,
  PRIMARY KEY (on_chain_id, organiser));
CREATE TABLE IF NOT EXISTS txs (
  tx_hash TEXT NOT NULL,
  address TEXT NOT NULL,
  kind TEXT NOT NULL,
  event_id INT,
  booking_id INT,
  created BIGINT NOT NULL,
  PRIMARY KEY (tx_hash, address));
CREATE INDEX IF NOT EXISTS txs_event_idx ON txs (event_id);
CREATE INDEX IF NOT EXISTS txs_address_idx ON txs (address);
-- The vendor's own account of what went wrong. The money decision lives on-chain.
CREATE TABLE IF NOT EXISTS disputes (
  booking_id INT NOT NULL,
  event_id INT NOT NULL,
  raised_by TEXT NOT NULL,
  reason TEXT NOT NULL DEFAULT '',
  created BIGINT NOT NULL,
  PRIMARY KEY (booking_id, raised_by));
-- Statements from either side, the admin's notes, and the admin's requests for more evidence.
CREATE TABLE IF NOT EXISTS dispute_notes (
  id SERIAL PRIMARY KEY,
  booking_id INT NOT NULL,
  author TEXT NOT NULL,
  kind TEXT NOT NULL,
  body TEXT NOT NULL,
  deadline BIGINT,
  created BIGINT NOT NULL);
CREATE INDEX IF NOT EXISTS dispute_notes_booking_idx ON dispute_notes (booking_id);
CREATE TABLE IF NOT EXISTS evidence (
  id SERIAL PRIMARY KEY,
  booking_id INT NOT NULL,
  uploader TEXT NOT NULL,
  filename TEXT NOT NULL,
  mime TEXT NOT NULL,
  size INT NOT NULL,
  sha256 TEXT NOT NULL,
  data BYTEA NOT NULL,
  created BIGINT NOT NULL);
CREATE INDEX IF NOT EXISTS evidence_booking_idx ON evidence (booking_id);

CREATE TABLE IF NOT EXISTS challenges (
  address TEXT PRIMARY KEY, message TEXT NOT NULL, expires BIGINT NOT NULL);
CREATE TABLE IF NOT EXISTS sessions (
  token TEXT PRIMARY KEY, address TEXT NOT NULL, expires BIGINT NOT NULL);
CREATE TABLE IF NOT EXISTS users (
  address TEXT PRIMARY KEY,
  display_name TEXT NOT NULL DEFAULT '',
  is_vendor BOOLEAN NOT NULL DEFAULT TRUE,
  is_organiser BOOLEAN NOT NULL DEFAULT TRUE);
CREATE TABLE IF NOT EXISTS events (
  on_chain_id INT PRIMARY KEY,
  organiser TEXT NOT NULL,
  title TEXT NOT NULL,
  description TEXT NOT NULL DEFAULT '',
  location TEXT NOT NULL DEFAULT '',
  category TEXT NOT NULL DEFAULT '',
  image_url TEXT NOT NULL DEFAULT '',
  event_time BIGINT NOT NULL);
CREATE TABLE IF NOT EXISTS txs (
  tx_hash TEXT PRIMARY KEY,
  address TEXT NOT NULL,
  kind TEXT NOT NULL,
  event_id INT,
  booking_id INT,
  created BIGINT NOT NULL);
CREATE TABLE IF NOT EXISTS disputes (
  booking_id INT PRIMARY KEY,
  event_id INT NOT NULL,
  raised_by TEXT NOT NULL,
  reason TEXT NOT NULL DEFAULT '',
  admin_note TEXT NOT NULL DEFAULT '',
  created BIGINT NOT NULL);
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

-- Private field, session, and Witness bytes. Catalog heads stay in witness_heads.
-- Engine calculation results stay in readings. This table holds the immutable
-- objects that previously lived in separate Cloudflare R2 buckets.
CREATE TABLE private_objects (
  store text NOT NULL CHECK (store IN ('sessions', 'fields', 'witness')),
  object_key text NOT NULL CHECK (char_length(object_key) BETWEEN 1 AND 512),
  bytes bytea NOT NULL CHECK (octet_length(bytes) BETWEEN 1 AND 33554432),
  sha256 text NOT NULL CHECK (sha256 ~ '^[0-9a-f]{64}$'),
  etag text NOT NULL CHECK (char_length(etag) BETWEEN 3 AND 80),
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (store, object_key)
);
CREATE INDEX private_objects_updated ON private_objects (store, updated_at);

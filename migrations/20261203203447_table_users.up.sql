-- Add up migration script here
CREATE TABLE users (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    created_at: TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at: TIMESTAMPTZ,
    deleted_at: TIMESTAMPTZ
);
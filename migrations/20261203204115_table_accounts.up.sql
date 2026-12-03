-- Add up migration script here
CREATE TABLE accounts (
    id uuid PRIMARY KEY,
    balance INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ,
    deleted_at TIMESTAMPTZ,
    
    user_id UUID REFERENCES users (id),
);
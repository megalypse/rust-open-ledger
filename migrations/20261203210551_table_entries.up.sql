-- Add up migration script here
CREATE TABLE entries(
    id UUID PRIMARY KEY,
    amount BIGINT NOT NULL,
    currency VARCHAR(3) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    user_id UUID REFERENCES users(id),
    transaction_id UUID REFERENCES transactions(id)
);
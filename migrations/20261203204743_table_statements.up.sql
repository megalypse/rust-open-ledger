-- Add up migration script here
CREATE TABLE statements (
    id UUID PRIMARY KEY,
    end_balance INTEGER NOT NULL,
    closes_at TIMESTAMPTZ NOT NULL,
    overdue_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    user_id UUID REFERENCES users(id)
);

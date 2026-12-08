-- Add up migration script here
CREATE TABLE transactions (
    id UUID PRIMARY KEY,
    reference_id UUID NOT NULL,
    balance_type TEXT NOT NULL,
    transaction_type TEXT NOT NULL,
    transaction_status TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NULL,
    
    sender_id UUID REFERENCES users(id),
    sender_account_id UUID REFERENCES accounts(id),
    recipient_id UUID REFERENCES users(id),
    recipient_account_id UUID REFERENCES accounts(id),
    statement_id UUID REFERENCES statements(id),
    original_transaction UUID REFERENCES transactions(id)
);
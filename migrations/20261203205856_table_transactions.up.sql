-- Add up migration script here
CREATE TABLE transactions (
    id UUID PRIMARY KEY,
    reference_id UUID NOT NULL,
    balance_type STRING NOT NULL,
    transaction_type STRING NOT NULL,
    transaction_status STRING NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ,
    
    from UUID REFERENCES users(id),
    to UUID REFERENCES users(id),
    statement_id UUID REFERENCES statements(id),
    original_transaction UUID REFERENCES transactions(id)
);
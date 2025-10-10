-- Sample Rust API Database Schema
-- This schema defines the accounts table for the Spanner database

CREATE TABLE accounts (
    id STRING(36) NOT NULL,
    name STRING(255) NOT NULL,
    email STRING(255) NOT NULL,
    account_type STRING(50) NOT NULL,
    status STRING(50) NOT NULL,
    created_at TIMESTAMP NOT NULL OPTIONS (allow_commit_timestamp=true),
    updated_at TIMESTAMP NOT NULL OPTIONS (allow_commit_timestamp=true),
) PRIMARY KEY (id);

-- Create unique index on email
CREATE UNIQUE INDEX idx_accounts_email ON accounts (email);

-- Create index on account_type for filtering
CREATE INDEX idx_accounts_type ON accounts (account_type);

-- Create index on status for filtering
CREATE INDEX idx_accounts_status ON accounts (status);
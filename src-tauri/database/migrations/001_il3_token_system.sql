-- iL3-MuziK Token System Database Schema
-- This migration adds tables for token balances, streaming sessions, and rewards

-- Create user token balances table
CREATE TABLE IF NOT EXISTS user_token_balances (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id TEXT NOT NULL UNIQUE,
    wallet_address TEXT NOT NULL UNIQUE,
    ile_balance INTEGER NOT NULL DEFAULT 0,
    total_spent INTEGER NOT NULL DEFAULT 0,
    total_earned INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id)
);

-- Create streaming sessions table
CREATE TABLE IF NOT EXISTS streaming_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL UNIQUE,
    user_id TEXT NOT NULL,
    artist_id TEXT NOT NULL,
    track_id TEXT NOT NULL,
    start_time TIMESTAMP NOT NULL,
    end_time TIMESTAMP,
    minutes_streamed INTEGER DEFAULT 0,
    iles_spent INTEGER DEFAULT 0,
    status TEXT DEFAULT 'active', -- active, completed, cancelled
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (artist_id) REFERENCES users(id),
    FOREIGN KEY (track_id) REFERENCES tracks(id)
);

-- Create reward distribution history table
CREATE TABLE IF NOT EXISTS reward_distributions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    distribution_id TEXT NOT NULL UNIQUE,
    session_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    artist_id TEXT NOT NULL,
    total_amount INTEGER NOT NULL,
    tax_address_amount INTEGER NOT NULL,
    artist_amount INTEGER NOT NULL,
    platform_amount INTEGER NOT NULL,
    transaction_hash TEXT,
    blockchain_status TEXT DEFAULT 'pending', -- pending, confirmed, failed
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES streaming_sessions(session_id),
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (artist_id) REFERENCES users(id)
);

-- Create artist earnings summary table
CREATE TABLE IF NOT EXISTS artist_earnings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    artist_id TEXT NOT NULL UNIQUE,
    total_earned INTEGER NOT NULL DEFAULT 0,
    total_withdrawn INTEGER NOT NULL DEFAULT 0,
    pending_amount INTEGER NOT NULL DEFAULT 0,
    withdrawal_wallet_address TEXT,
    last_withdrawal_at TIMESTAMP,
    total_streams INTEGER DEFAULT 0,
    avg_stream_revenue REAL DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (artist_id) REFERENCES users(id)
);

-- Create wallet transactions table
CREATE TABLE IF NOT EXISTS wallet_transactions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    transaction_id TEXT NOT NULL UNIQUE,
    wallet_address TEXT NOT NULL,
    transaction_type TEXT NOT NULL, -- purchase, streaming_cost, artist_reward, withdrawal, deposit
    amount INTEGER NOT NULL,
    transaction_hash TEXT UNIQUE,
    blockchain_status TEXT DEFAULT 'pending', -- pending, confirmed, failed
    blockchain_network TEXT NOT NULL, -- ethereum, polygon, etc.
    chain_id INTEGER,
    from_address TEXT,
    to_address TEXT,
    metadata TEXT, -- JSON field for additional data
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    confirmed_at TIMESTAMP,
    FOREIGN KEY (wallet_address) REFERENCES user_token_balances(wallet_address)
);

-- Create daily statistics table (for analytics)
CREATE TABLE IF NOT EXISTS daily_statistics (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    date DATE NOT NULL UNIQUE,
    total_iles_spent INTEGER DEFAULT 0,
    total_iles_distributed INTEGER DEFAULT 0,
    total_streams INTEGER DEFAULT 0,
    unique_streamers INTEGER DEFAULT 0,
    unique_artists INTEGER DEFAULT 0,
    avg_stream_duration REAL DEFAULT 0,
    platform_revenue INTEGER DEFAULT 0, -- 10% of total spent
    artist_revenue INTEGER DEFAULT 0, -- 70% of total spent
    tax_revenue INTEGER DEFAULT 0, -- 20% of total spent
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Create indices for better query performance
CREATE INDEX idx_user_balances_user_id ON user_token_balances(user_id);
CREATE INDEX idx_user_balances_wallet ON user_token_balances(wallet_address);
CREATE INDEX idx_streaming_sessions_user ON streaming_sessions(user_id);
CREATE INDEX idx_streaming_sessions_artist ON streaming_sessions(artist_id);
CREATE INDEX idx_streaming_sessions_status ON streaming_sessions(status);
CREATE INDEX idx_reward_distributions_artist ON reward_distributions(artist_id);
CREATE INDEX idx_reward_distributions_user ON reward_distributions(user_id);
CREATE INDEX idx_reward_distributions_status ON reward_distributions(blockchain_status);
CREATE INDEX idx_artist_earnings_artist_id ON artist_earnings(artist_id);
CREATE INDEX idx_wallet_transactions_address ON wallet_transactions(wallet_address);
CREATE INDEX idx_wallet_transactions_status ON wallet_transactions(blockchain_status);
CREATE INDEX idx_wallet_transactions_type ON wallet_transactions(transaction_type);
CREATE INDEX idx_daily_statistics_date ON daily_statistics(date);

-- Create view for artist monthly earnings
CREATE VIEW artist_monthly_earnings AS
SELECT
    artist_id,
    strftime('%Y-%m', created_at) as month,
    COUNT(*) as total_distributions,
    SUM(artist_amount) as total_earned,
    AVG(artist_amount) as avg_reward,
    DATE(MAX(created_at)) as last_distribution_date
FROM reward_distributions
GROUP BY artist_id, month;

-- Create view for user streaming statistics
CREATE VIEW user_streaming_stats AS
SELECT
    user_id,
    COUNT(*) as total_streams,
    SUM(iles_spent) as total_iles_spent,
    SUM(minutes_streamed) as total_minutes_streamed,
    AVG(minutes_streamed) as avg_stream_length,
    DATE(MAX(end_time)) as last_stream_date
FROM streaming_sessions
WHERE status = 'completed'
GROUP BY user_id;

-- Triggers for automatic timestamp updates
CREATE TRIGGER update_user_balances_timestamp
AFTER UPDATE ON user_token_balances
FOR EACH ROW
BEGIN
    UPDATE user_token_balances SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
END;

CREATE TRIGGER update_artist_earnings_timestamp
AFTER UPDATE ON artist_earnings
FOR EACH ROW
BEGIN
    UPDATE artist_earnings SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
END;

-- Migration metadata table
CREATE TABLE IF NOT EXISTS migration_metadata (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    migration_name TEXT NOT NULL UNIQUE,
    executed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    description TEXT
);

-- Record this migration
INSERT INTO migration_metadata (migration_name, description) VALUES
('001_il3_token_system', 'Add token system schema for iL3-MuziK');

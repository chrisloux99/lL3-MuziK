/// iL3-MuziK Token System Module
/// Handles token balance, streaming costs, and reward calculations
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Token constants
pub const ILE_PER_MINUTE: u64 = 1; // 1 ile = 1 minute of streaming
pub const ILES_PER_DOLLAR: u64 = 1000; // 1000 iles = $1 USD
pub const TAX_PERCENTAGE: u64 = 20; // 20% goes to tax address
pub const ARTIST_PERCENTAGE: u64 = 70; // 70% goes to artist
pub const PLATFORM_PERCENTAGE: u64 = 10; // 10% goes to platform

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserBalance {
    pub user_id: String,
    pub wallet_address: String,
    pub ile_balance: u64,
    pub total_spent: u64,
    pub total_earned: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamingSession {
    pub session_id: String,
    pub user_id: String,
    pub track_id: String,
    pub artist_id: String,
    pub start_time: i64,
    pub end_time: Option<i64>,
    pub minutes_streamed: u64,
    pub iles_spent: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardDistribution {
    pub transaction_id: String,
    pub total_amount: u64,
    pub tax_address_amount: u64,
    pub artist_amount: u64,
    pub platform_amount: u64,
    pub timestamp: i64,
}

/// Token system manager
pub struct TokenSystem {
    user_balances: HashMap<String, UserBalance>,
    streaming_sessions: HashMap<String, StreamingSession>,
    reward_history: Vec<RewardDistribution>,
}

impl TokenSystem {
    pub fn new() -> Self {
        TokenSystem {
            user_balances: HashMap::new(),
            streaming_sessions: HashMap::new(),
            reward_history: Vec::new(),
        }
    }

    /// Initialize user balance
    pub fn initialize_user_balance(
        &mut self,
        user_id: String,
        wallet_address: String,
        initial_balance: u64,
    ) -> UserBalance {
        let balance = UserBalance {
            user_id: user_id.clone(),
            wallet_address,
            ile_balance: initial_balance,
            total_spent: 0,
            total_earned: 0,
        };
        self.user_balances
            .insert(user_id.clone(), balance.clone());
        balance
    }

    /// Get user balance
    pub fn get_user_balance(&self, user_id: &str) -> Option<UserBalance> {
        self.user_balances.get(user_id).cloned()
    }

    /// Start a streaming session
    pub fn start_streaming_session(
        &mut self,
        user_id: String,
        track_id: String,
        artist_id: String,
    ) -> Result<StreamingSession, String> {
        let user = self
            .user_balances
            .get(&user_id)
            .ok_or("User not found")?;

        if user.ile_balance < ILE_PER_MINUTE {
            return Err(format!(
                "Insufficient balance. Required: {} iles, Available: {} iles",
                ILE_PER_MINUTE, user.ile_balance
            ));
        }

        let session = StreamingSession {
            session_id: Uuid::new_v4().to_string(),
            user_id: user_id.clone(),
            track_id,
            artist_id,
            start_time: chrono::Local::now().timestamp(),
            end_time: None,
            minutes_streamed: 0,
            iles_spent: 0,
        };

        self.streaming_sessions
            .insert(session.session_id.clone(), session.clone());
        Ok(session)
    }

    /// Update streaming session (should be called every minute)
    pub fn update_streaming_session(
        &mut self,
        session_id: &str,
    ) -> Result<StreamingSession, String> {
        let mut session = self
            .streaming_sessions
            .get(session_id)
            .ok_or("Session not found")?
            .clone();

        // Calculate minutes elapsed
        let now = chrono::Local::now().timestamp();
        let minutes_elapsed = ((now - session.start_time) / 60) as u64;

        if minutes_elapsed > session.minutes_streamed {
            let minutes_to_charge = minutes_elapsed - session.minutes_streamed;
            let iles_to_charge = minutes_to_charge * ILE_PER_MINUTE;

            // Check if user has enough balance
            let user = self
                .user_balances
                .get_mut(&session.user_id)
                .ok_or("User not found")?;

            if user.ile_balance < iles_to_charge {
                return Err("Insufficient balance to continue streaming".to_string());
            }

            // Deduct iles from user
            user.ile_balance -= iles_to_charge;
            user.total_spent += iles_to_charge;

            // Update session
            session.minutes_streamed = minutes_elapsed;
            session.iles_spent += iles_to_charge;
        }

        self.streaming_sessions
            .insert(session_id.to_string(), session.clone());
        Ok(session)
    }

    /// End streaming session and distribute rewards
    pub fn end_streaming_session(
        &mut self,
        session_id: &str,
    ) -> Result<RewardDistribution, String> {
        let mut session = self
            .streaming_sessions
            .remove(session_id)
            .ok_or("Session not found")?;

        session.end_time = Some(chrono::Local::now().timestamp());

        // Calculate reward distribution
        let total_iles_spent = session.iles_spent;
        let tax_amount = (total_iles_spent * TAX_PERCENTAGE) / 100;
        let artist_amount = (total_iles_spent * ARTIST_PERCENTAGE) / 100;
        let platform_amount = (total_iles_spent * PLATFORM_PERCENTAGE) / 100;

        // Update artist balance
        let artist_user = self
            .user_balances
            .get_mut(&session.artist_id)
            .ok_or("Artist not found")?;
        artist_user.ile_balance += artist_amount;
        artist_user.total_earned += artist_amount;

        let distribution = RewardDistribution {
            transaction_id: Uuid::new_v4().to_string(),
            total_amount: total_iles_spent,
            tax_address_amount: tax_amount,
            artist_amount,
            platform_amount,
            timestamp: chrono::Local::now().timestamp(),
        };

        self.reward_history.push(distribution.clone());
        Ok(distribution)
    }

    /// Get reward history for user
    pub fn get_reward_history(&self) -> Vec<RewardDistribution> {
        self.reward_history.clone()
    }

    /// Convert iles to USD
    pub fn iles_to_usd(iles: u64) -> f64 {
        (iles as f64) / (ILES_PER_DOLLAR as f64)
    }

    /// Convert USD to iles
    pub fn usd_to_iles(usd: f64) -> u64 {
        (usd * (ILES_PER_DOLLAR as f64)) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iles_to_usd_conversion() {
        assert_eq!(TokenSystem::iles_to_usd(1000), 1.0);
        assert_eq!(TokenSystem::iles_to_usd(2000), 2.0);
    }

    #[test]
    fn test_usd_to_iles_conversion() {
        assert_eq!(TokenSystem::usd_to_iles(1.0), 1000);
        assert_eq!(TokenSystem::usd_to_iles(2.0), 2000);
    }

    #[test]
    fn test_user_balance_creation() {
        let mut token_system = TokenSystem::new();
        let balance = token_system.initialize_user_balance(
            "user1".to_string(),
            "0x1234".to_string(),
            5000,
        );
        assert_eq!(balance.ile_balance, 5000);
        assert_eq!(balance.user_id, "user1");
    }

    #[test]
    fn test_reward_distribution_percentages() {
        let total = 1000;
        let tax = (total * TAX_PERCENTAGE) / 100;
        let artist = (total * ARTIST_PERCENTAGE) / 100;
        let platform = (total * PLATFORM_PERCENTAGE) / 100;

        assert_eq!(tax, 200);
        assert_eq!(artist, 700);
        assert_eq!(platform, 100);
        assert_eq!(tax + artist + platform, 1000);
    }
}

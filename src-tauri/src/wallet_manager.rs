/// Wallet Integration Module for iL3-MuziK
/// Handles Ethereum wallet connection, signing, and transactions
use ethers::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletInfo {
    pub address: String,
    pub connected: bool,
    pub network: String,
    pub balance: String, // In wei
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionInfo {
    pub tx_hash: String,
    pub from: String,
    pub to: String,
    pub amount: String,
    pub status: String, // "pending", "confirmed", "failed"
}

/// Wallet Manager for handling Web3 interactions
pub struct WalletManager {
    provider: Option<Arc<Provider<Http>>>,
    signer: Option<LocalWallet>,
}

impl WalletManager {
    pub fn new() -> Self {
        WalletManager {
            provider: None,
            signer: None,
        }
    }

    /// Connect to Ethereum network
    pub fn connect_to_network(&mut self, rpc_url: &str) -> Result<(), String> {
        let provider = Provider::<Http>::try_from(rpc_url)
            .map_err(|e| format!("Failed to connect to network: {}", e))?;

        self.provider = Some(Arc::new(provider));
        Ok(())
    }

    /// Connect wallet from private key
    pub fn connect_wallet(&mut self, private_key: &str, chain_id: u64) -> Result<String, String> {
        let wallet = private_key
            .parse::<LocalWallet>()
            .map_err(|e| format!("Invalid private key: {}", e))?
            .with_chain_id(chain_id);

        let address = format!("{:?}", wallet.address());
        self.signer = Some(wallet);

        Ok(address)
    }

    /// Connect with mnemonic phrase
    pub fn connect_wallet_mnemonic(
        &mut self,
        mnemonic: &str,
        path: &str,
        chain_id: u64,
    ) -> Result<String, String> {
        let mnemonic_obj = mnemonic.parse::<MnemonicBuilder<English>>()
            .map_err(|e| format!("Invalid mnemonic: {}", e))?
            .derivation_path(path)
            .map_err(|e| format!("Invalid derivation path: {}", e))?
            .build()
            .map_err(|e| format!("Failed to build wallet: {}", e))?;

        let wallet = mnemonic_obj.with_chain_id(chain_id);
        let address = format!("{:?}", wallet.address());
        self.signer = Some(wallet);

        Ok(address)
    }

    /// Get current wallet address
    pub fn get_wallet_address(&self) -> Result<String, String> {
        self.signer
            .as_ref()
            .map(|w| format!("{:?}", w.address()))
            .ok_or("Wallet not connected".to_string())
    }

    /// Get wallet balance
    pub async fn get_balance(&self) -> Result<String, String> {
        let provider = self.provider.as_ref().ok_or("Not connected to network")?;
        let signer = self.signer.as_ref().ok_or("Wallet not connected")?;

        let balance = provider
            .get_balance(signer.address(), None)
            .await
            .map_err(|e| format!("Failed to get balance: {}", e))?;

        Ok(balance.to_string())
    }

    /// Sign a message
    pub fn sign_message(&self, message: &str) -> Result<String, String> {
        let signer = self.signer.as_ref().ok_or("Wallet not connected")?;
        let signature = signer
            .sign_message(message.as_bytes())
            .map_err(|e| format!("Failed to sign message: {}", e))?;

        Ok(format!("{:?}", signature))
    }

    /// Verify signed message
    pub fn verify_message(message: &str, signature: &str, address: &str) -> Result<bool, String> {
        let sig = signature
            .parse::<Signature>()
            .map_err(|e| format!("Invalid signature: {}", e))?;

        let address_obj = address
            .parse::<Address>()
            .map_err(|e| format!("Invalid address: {}", e))?;

        match sig.verify(message, address_obj) {
            Ok(recovered) => Ok(recovered == address_obj),
            Err(_) => Ok(false),
        }
    }

    /// Get network information
    pub async fn get_network_info(&self) -> Result<(u64, String), String> {
        let provider = self.provider.as_ref().ok_or("Not connected to network")?;

        let chain_id = provider
            .get_chainid()
            .await
            .map_err(|e| format!("Failed to get chain ID: {}", e))?;

        let network_name = match chain_id.as_u64() {
            1 => "Ethereum Mainnet".to_string(),
            5 => "Goerli Testnet".to_string(),
            137 => "Polygon Mainnet".to_string(),
            80001 => "Polygon Mumbai Testnet".to_string(),
            _ => format!("Chain ID: {}", chain_id),
        };

        Ok((chain_id.as_u64(), network_name))
    }

    /// Check if wallet is connected
    pub fn is_connected(&self) -> bool {
        self.provider.is_some() && self.signer.is_some()
    }

    /// Disconnect wallet
    pub fn disconnect(&mut self) {
        self.provider = None;
        self.signer = None;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamingTransaction {
    pub user_wallet: String,
    pub artist_wallet: String,
    pub track_id: String,
    pub amount_iles: u64,
    pub tx_hash: Option<String>,
    pub status: String,
}

impl Default for WalletManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallet_manager_creation() {
        let manager = WalletManager::new();
        assert!(!manager.is_connected());
    }

    #[tokio::test]
    async fn test_address_parsing() {
        // This would require a valid private key
        // Example: let wallet = "0x...".parse::<LocalWallet>().unwrap();
        // assert_eq!(format!("{:?}", wallet.address()), expected_address);
    }
}

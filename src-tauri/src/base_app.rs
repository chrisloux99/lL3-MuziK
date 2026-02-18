/// Base Mini App SDK Integration
/// Handles integration with the Farcaster Mini App SDK for Base app support

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseAppContext {
    pub is_miniapp: bool,
    pub user_fid: Option<u64>,
    pub username: Option<String>,
    pub avatar_url: Option<String>,
    pub verified_addresses: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseAppConfig {
    pub app_name: String,
    pub app_url: String,
    pub manifest_url: String,
    pub webhook_url: String,
}

/// Base Mini App Manager
pub struct BaseAppManager {
    config: BaseAppConfig,
    context: Option<BaseAppContext>,
}

impl BaseAppManager {
    pub fn new(config: BaseAppConfig) -> Self {
        BaseAppManager {
            config,
            context: None,
        }
    }

    /// Initialize the Base Mini App SDK
    #[cfg(target_arch = "wasm32")]
    pub async fn initialize(&mut self) -> Result<(), String> {
        // Import SDK dynamically
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_namespace = ["window"])]
            fn eval(code: &str) -> JsValue;
        }

        // Load and initialize SDK
        self.signal_ready().await?;

        Ok(())
    }

    /// Signal to the Base app that the Mini App is ready to display
    pub async fn signal_ready(&self) -> Result<(), String> {
        #[cfg(target_arch = "wasm32")]
        {
            // This would be called via the actual SDK
            // await sdk.actions.ready();
            web_sys::console::log_1(&"iL3-MuziK Mini App ready!".into());
        }
        Ok(())
    }

    /// Get the user's Farcaster context
    pub fn get_user_context(&self) -> Option<BaseAppContext> {
        self.context.clone()
    }

    /// Set the user context from Base
    pub fn set_user_context(&mut self, context: BaseAppContext) {
        self.context = Some(context);
    }

    /// Check if running as a Mini App
    pub fn is_miniapp_context(&self) -> bool {
        self.context.as_ref().map_or(false, |c| c.is_miniapp)
    }

    /// Get verified user addresses from Farcaster
    pub fn get_verified_addresses(&self) -> Vec<String> {
        self.context
            .as_ref()
            .map_or(vec![], |c| c.verified_addresses.clone())
    }

    /// Get the user's primary Ethereum address
    pub fn get_primary_address(&self) -> Option<String> {
        self.get_verified_addresses().first().cloned()
    }

    /// Trigger a transaction (if supported by Base SDK)
    pub async fn trigger_transaction(
        &self,
        to: &str,
        value: &str,
        data: &str,
    ) -> Result<String, String> {
        // This would call the SDK's transaction method
        // sdk.actions.sendTransaction(...)
        Ok("transaction_initiated".to_string())
    }

    /// Open a URL in a new window
    pub fn open_url(&self, url: &str) -> Result<(), String> {
        #[cfg(target_arch = "wasm32")]
        {
            web_sys::window()
                .ok_or("No window object".to_string())?
                .open_with_url(url)
                .map_err(|_| "Failed to open URL".to_string())?;
        }
        Ok(())
    }

    /// Share content in Farcaster
    pub async fn share_cast(&self, text: &str, embedding_url: Option<&str>) -> Result<(), String> {
        // This would call the SDK's share method
        // sdk.actions.shareCast(text, embedding_url);
        Ok(())
    }

    /// Get app configuration
    pub fn config(&self) -> &BaseAppConfig {
        &self.config
    }
}

impl Default for BaseAppManager {
    fn default() -> Self {
        BaseAppManager::new(BaseAppConfig {
            app_name: "iL3-MuziK".to_string(),
            app_url: "https://il3muzik.app".to_string(),
            manifest_url: "https://il3muzik.app/.well-known/farcaster.json".to_string(),
            webhook_url: "https://api.il3muzik.app/webhook".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_app_manager_creation() {
        let manager = BaseAppManager::default();
        assert_eq!(manager.config().app_name, "iL3-MuziK");
        assert!(!manager.is_miniapp_context());
    }

    #[test]
    fn test_context_management() {
        let mut manager = BaseAppManager::default();
        let context = BaseAppContext {
            is_miniapp: true,
            user_fid: Some(12345),
            username: Some("user".to_string()),
            avatar_url: None,
            verified_addresses: vec!["0x1234".to_string()],
        };

        manager.set_user_context(context.clone());
        assert!(manager.is_miniapp_context());
        assert_eq!(manager.get_user_context().unwrap().user_fid, Some(12345));
    }

    #[test]
    fn test_verified_addresses() {
        let mut manager = BaseAppManager::default();
        let addresses = vec!["0xaddr1".to_string(), "0xaddr2".to_string()];
        let context = BaseAppContext {
            is_miniapp: true,
            user_fid: Some(1),
            username: None,
            avatar_url: None,
            verified_addresses: addresses.clone(),
        };

        manager.set_user_context(context);
        assert_eq!(manager.get_verified_addresses(), addresses);
        assert_eq!(manager.get_primary_address(), Some("0xaddr1".to_string()));
    }
}

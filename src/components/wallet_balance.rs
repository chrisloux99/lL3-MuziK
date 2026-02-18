/// Wallet Balance Component for iL3-MuziK
/// Displays user's iL3 token balance and streaming stats
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletStats {
    pub user_address: String,
    pub ile_balance: u64,
    pub usd_value: f64,
    pub total_spent: u64,
    pub total_earned: u64,
    pub active_streaming: bool,
    pub minutes_streamed_today: u64,
}

/// Display wallet stats and balance
#[component]
pub fn WalletBalanceWidget(wallet_stats: WalletStats) -> impl IntoView {
    // Convert iL3 tokens to USD (1000 iles = $1)
    let usd_value = (wallet_stats.ile_balance as f64) / 1000.0;
    let total_spent_usd = (wallet_stats.total_spent as f64) / 1000.0;
    let total_earned_usd = (wallet_stats.total_earned as f64) / 1000.0;

    view! {
        <div class="wallet-balance-widget">
            <div class="balance-header">
                <h3>"Wallet Balance"</h3>
                <span class="wallet-address">{wallet_stats.user_address.clone()}</span>
            </div>

            <div class="balance-display">
                <div class="balance-primary">
                    <span class="ile-amount">{wallet_stats.ile_balance}</span>
                    <span class="ile-unit">"iL3"</span>
                </div>
                <div class="balance-secondary">
                    <span class="usd-equivalent">"≈ $"</span>
                    <span class="usd-amount">{format!("{:.2}", usd_value)}</span>
                </div>
            </div>

            <div class="balance-stats">
                <div class="stat-item">
                    <span class="stat-label">"Today Spent"</span>
                    <span class="stat-value spent">{wallet_stats.total_spent} " iL3 ($"
                        {format!("{:.2}", total_spent_usd)}")"</span>
                </div>
                <div class="stat-item">
                    <span class="stat-label">"Total Earned"</span>
                    <span class="stat-value earned">{wallet_stats.total_earned} " iL3 ($"
                        {format!("{:.2}", total_earned_usd)}")"</span>
                </div>
                <div class="stat-item">
                    <span class="stat-label">"Streaming Time Today"</span>
                    <span class="stat-value">{wallet_stats.minutes_streamed_today} " min"</span>
                </div>
            </div>

            {if wallet_stats.active_streaming {
                view! {
                    <div class="streaming-indicator">
                        <span class="pulse-dot"></span>
                        <span>"Streaming - 1 iL3 per minute"</span>
                    </div>
                }
                .into_view()
            } else {
                view! {
                    <div class="streaming-indicator inactive">
                        <span>"Ready to stream"</span>
                    </div>
                }
                .into_view()
            }}
        </div>
    }
}

/// Connect Wallet Component
#[component]
pub fn WalletConnector(
    on_connect: impl Fn(String) + 'static,
    is_connected: bool,
) -> impl IntoView {
    view! {
        <div class="wallet-connector">
            {if is_connected {
                view! {
                    <button class="wallet-btn connected" disabled>
                        "✓ Connected"
                    </button>
                }
                .into_view()
            } else {
                view! {
                    <button
                        class="wallet-btn"
                        on:click=move |_| {
                            on_connect("metamask".to_string());
                        }
                    >
                        "Connect MetaMask"
                    </button>
                }
                .into_view()
            }}
        </div>
    }
}

/// Artist Earnings Dashboard
#[component]
pub fn ArtistEarningsDashboard(
    artist_address: String,
    total_earned: u64,
    pending_amount: u64,
    streams_count: u64,
) -> impl IntoView {
    let pending_usd = (pending_amount as f64) / 1000.0;
    let total_earned_usd = (total_earned as f64) / 1000.0;

    view! {
        <div class="artist-earnings-dashboard">
            <div class="earnings-header">
                <h3>"Artist Earnings"</h3>
                <span class="artist-address">{artist_address}</span>
            </div>

            <div class="earnings-cards">
                <div class="earning-card">
                    <span class="card-label">"Total Earned"</span>
                    <span class="card-value">{total_earned} " iL3"</span>
                    <span class="card-usd">"$" {format!("{:.2}", total_earned_usd)}</span>
                </div>

                <div class="earning-card highlight">
                    <span class="card-label">"Pending Withdrawal"</span>
                    <span class="card-value">{pending_amount} " iL3"</span>
                    <span class="card-usd">"$" {format!("{:.2}", pending_usd)}</span>
                    {if pending_amount > 0 {
                        view! {
                            <button class="withdraw-btn">"Withdraw Now"</button>
                        }
                        .into_view()
                    } else {
                        "".into_view()
                    }}
                </div>

                <div class="earning-card">
                    <span class="card-label">"Total Streams"</span>
                    <span class="card-value">{streams_count}</span>
                    <span class="card-subtext">"listeners this month"</span>
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usd_conversion() {
        let balance = 5000; // 5 iL3 = $5
        let usd = (balance as f64) / 1000.0;
        assert_eq!(usd, 5.0);
    }
}

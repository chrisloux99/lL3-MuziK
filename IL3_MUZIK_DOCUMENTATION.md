# iL3-MuziK: Decentralized Music Streaming with OnChain Rewards

## Overview

iL3-MuziK is a decentralized music streaming platform built on Ethereum, enabling artists to monetize their work through a transparent, blockchain-based reward system. Users pay with iL3 tokens (1000 iL3 = $1 USD) to stream music, and rewards are automatically distributed across three parties.

## Token Economics

### iL3 Token (IL3)

- **Total Supply**: Configurable at contract deployment
- **Decimals**: 18 (standard ERC-20)
- **Use Cases**:
  - Streaming payments (1 iL3 = 1 minute of streaming)
  - Artist rewards
  - Platform governance (future)

### Token Conversion

- **1000 iL3 = $1 USD**
- Users can purchase iL3 tokens via integrated payment gateway
- Real-time market price syncing

## Streaming Model

### Cost Structure

Each minute of streaming costs **1 iL3** token to the user.

### Reward Distribution

When a user streams for 1 minute (paying 1 iL3), the distribution is:

| Recipient | Percentage | Amount (iL3) |
|-----------|-----------|------------|
| Artist | 70% | 0.7 |
| Tax Address | 20% | 0.2 |
| Platform | 10% | 0.1 |
| **Total** | **100%** | **1.0** |

### Example

- User streams a 3-minute song
- Cost: 3 iL3 (≈ $0.003)
- Distribution:
  - Artist receives: 2.1 iL3 ($0.0021)
  - Tax address receives: 0.6 iL3 ($0.0006)
  - Platform receives: 0.3 iL3 ($0.0003)

## Architecture

### Backend Stack

- **Language**: Rust
- **Framework**: Tauri (cross-platform desktop)
- **Blockchain Integration**: Ethers-rs, Web3.rs
- **Smart Contracts**: Solidity (Ethereum)

### Smart Contracts

#### 1. IL3Token.sol

Standard ERC-20 token contract for iL3 token.

**Key Functions**:
- `transfer()` - Transfer tokens
- `approve()` - Approve spending
- `transferFrom()` - Transfer from approved account

#### 2. StreamingRewardDistributor.sol

Main contract handling streaming sessions and reward distribution.

**Key Functions**:

```solidity
// Record a streaming session
recordStreamingSession(
  address _user,
  address _artist,
  string _trackId,
  uint256 _ilesSpent
) returns (bytes32 sessionId)

// Distribute rewards from a session
distributeRewards(bytes32 _sessionId)

// Withdraw artist earnings
withdrawArtistEarnings()

// Get artist earnings info
getArtistEarnings(address _artist) returns (ArtistEarnings)
```

**Events**:
- `StreamingSessionCreated` - Emitted when session starts
- `RewardDistributed` - Emitted when rewards are distributed
- `ArtistWithdrawal` - Emitted when artist withdraws earnings

### Frontend Stack

- **Framework**: Leptos (WASM/Rust)
- **UI Components**: Custom Rust components
- **Styling**: SCSS
- **Wallet Integration**: ethers.js + Web3 providers

## Core Modules

### Token System Module (`token_system.rs`)

Manages token balances and streaming sessions in the backend.

```rust
pub struct TokenSystem {
    // Manages user balances, streaming sessions, and reward history
}

impl TokenSystem {
    // Initialize user balance
    pub fn initialize_user_balance(...) -> UserBalance

    // Start streaming session
    pub fn start_streaming_session(...) -> Result<StreamingSession>

    // Update streaming (charge iL3 per minute)
    pub fn update_streaming_session(...) -> Result<StreamingSession>

    // End session and distribute rewards
    pub fn end_streaming_session(...) -> Result<RewardDistribution>

    // Token conversion utilities
    pub fn iles_to_usd(iles: u64) -> f64
    pub fn usd_to_iles(usd: f64) -> u64
}
```

### Wallet Manager (`wallet_manager.rs`)

Handles Ethereum wallet connections and transactions.

```rust
pub struct WalletManager {
    // Manages provider and signer
}

impl WalletManager {
    // Connect to Ethereum RPC
    pub fn connect_to_network(&mut self, rpc_url: &str) -> Result<()>

    // Connect wallet from private key or mnemonic
    pub fn connect_wallet(&mut self, ...) -> Result<String>
    pub fn connect_wallet_mnemonic(&mut self, ...) -> Result<String>

    // Get wallet address and balance
    pub fn get_wallet_address(&self) -> Result<String>
    pub async fn get_balance(&self) -> Result<String>

    // Sign and verify messages
    pub fn sign_message(&self, message: &str) -> Result<String>
    pub fn verify_message(message, signature, address) -> Result<bool>

    // Get network information
    pub async fn get_network_info(&self) -> Result<(u64, String)>
}
```

### UI Components

#### WalletBalanceWidget

Displays user's current iL3 balance, USD equivalent, spending stats, and earnings.

```rust
WalletBalanceWidget {
    user_address: "0x...",
    ile_balance: 5000,
    usd_value: 5.0,
    total_spent: 1000,
    total_earned: 500,
    active_streaming: true,
    minutes_streamed_today: 45,
}
```

#### ArtistEarningsDashboard

Shows artist earnings, pending withdrawals, and stream counts.

```rust
ArtistEarningsDashboard {
    artist_address: "0x...",
    total_earned: 100000, // iL3
    pending_amount: 25000, // iL3
    streams_count: 12500,
}
```

## Smart Contract Deployment

### Step 1: Deploy IL3Token

```solidity
// Deploy with initial supply
IL3Token token = new IL3Token(1000000000); // 1 billion tokens
```

### Step 2: Deploy StreamingRewardDistributor

```solidity
// Deploy with token address and admin addresses
StreamingRewardDistributor distributor = new StreamingRewardDistributor(
    tokenAddress,
    taxAddress,
    platformAddress
);
```

### Step 3: Transfer tokens to distributor

```solidity
il3Token.transfer(distributorAddress, distributionAmount);
```

## Integration with Frontend

### Connecting Wallet

```rust
// In wallet manager
wallet_manager.connect_to_network("https://rpc.example.com");
wallet_manager.connect_wallet_mnemonic(mnemonic_phrase, "m/44'/60'/0'/0/0", 1);
```

### Recording Streaming Session

```rust
// Start streaming
let session = token_system.start_streaming_session(
    user_id,
    track_id,
    artist_id
);

// Update every minute
token_system.update_streaming_session(&session_id);

// End streaming and distribute rewards
let distribution = token_system.end_streaming_session(&session_id);
```

## Supported Networks

- **Ethereum Mainnet** (Chain ID: 1)
- **Goerli Testnet** (Chain ID: 5)
- **Polygon Mainnet** (Chain ID: 137)
- **Polygon Mumbai Testnet** (Chain ID: 80001)

## Security Considerations

1. **Private Keys**: Never hardcode or expose private keys
2. **Wallet Recovery**: Mnemonic phrases should be stored securely (hardware wallet preferred)
3. **Transaction Signing**: All transactions should be signed locally
4. **Rug Pull Prevention**: Liquidity locking and timelocks on upgrades
5. **Smart Contract Audits**: Contract should be audited before mainnet deployment

## Configuration

### Environment Variables

```bash
# Ethereum RPC endpoint
ETHEREUM_RPC_URL=https://rpc.example.com

# Contract addresses (set after deployment)
IL3_TOKEN_ADDRESS=0x...
STREAMING_DISTRIBUTOR_ADDRESS=0x...

# Admin addresses
TAX_ADDRESS=0x...
PLATFORM_ADDRESS=0x...

# Wallet settings
PRIVATE_KEY=0x... (or use mnemonic)
CHAIN_ID=1
```

## Testing

### Unit Tests

```bash
cargo test
```

### Smart Contract Tests

```bash
# Using Foundry or Hardhat
forge test
# or
npx hardhat test
```

## Roadmap

- [x] Token system with balance tracking
- [x] Streaming cost calculation (1 ile/minute)
- [x] Reward distribution logic (20/70/10 split)
- [x] Smart contracts
- [x] Wallet integration
- [ ] UI components and dashboards
- [ ] Mobile app support
- [ ] Advanced analytics dashboard
- [ ] Governance token voting
- [ ] DeFi integrations (staking, lending)
- [ ] Cross-chain support (Arbitrum, Optimism)
- [ ] NFT artist verification

## Support

For issues, questions, or contributions, please visit:
- **Website**: https://il3muzik.app
- **GitHub**: https://github.com/il3-muzik
- **Discord**: https://discord.gg/il3muzik

## License

iL3-MuziK is released under the GNU General Public License v3.0

---

**Version**: 1.0.0  
**Last Updated**: February 17, 2026

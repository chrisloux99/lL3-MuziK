# iL3-MuziK API Reference

## Table of Contents

- [Token System API](#token-system-api)
- [Wallet Manager API](#wallet-manager-api)
- [Smart Contract ABI](#smart-contract-abi)
- [Frontend Components](#frontend-components)
- [Database Schema](#database-schema)

## Token System API

### Module: `src-tauri/src/token_system.rs`

#### Constants

```rust
pub const ILE_PER_MINUTE: u64 = 1;           // 1 ile = 1 minute
pub const ILES_PER_DOLLAR: u64 = 1000;       // 1000 iles = $1
pub const TAX_PERCENTAGE: u64 = 20;          // 20% tax
pub const ARTIST_PERCENTAGE: u64 = 70;       // 70% to artist
pub const PLATFORM_PERCENTAGE: u64 = 10;     // 10% to platform
```

#### Data Structures

```rust
/// User balance information
pub struct UserBalance {
    pub user_id: String,
    pub wallet_address: String,
    pub ile_balance: u64,
    pub total_spent: u64,
    pub total_earned: u64,
}

/// Streaming session record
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

/// Reward distribution record
pub struct RewardDistribution {
    pub transaction_id: String,
    pub total_amount: u64,
    pub tax_address_amount: u64,
    pub artist_amount: u64,
    pub platform_amount: u64,
    pub timestamp: i64,
}
```

#### Methods

##### Initialize User Balance

```rust
pub fn initialize_user_balance(
    &mut self,
    user_id: String,
    wallet_address: String,
    initial_balance: u64,
) -> UserBalance
```

**Parameters**:
- `user_id`: Unique user identifier
- `wallet_address`: Ethereum wallet address (0x...)
- `initial_balance`: Initial iL3 balance (in iles)

**Returns**: `UserBalance` struct with initialized values

**Example**:
```rust
let balance = token_system.initialize_user_balance(
    "user_123".to_string(),
    "0x1234567890123456789012345678901234567890".to_string(),
    10000, // 10 iL3
)?;
```

##### Get User Balance

```rust
pub fn get_user_balance(&self, user_id: &str) -> Option<UserBalance>
```

**Parameters**:
- `user_id`: User identifier

**Returns**: `Some(UserBalance)` if exists, `None` otherwise

**Example**:
```rust
if let Some(balance) = token_system.get_user_balance("user_123") {
    println!("Balance: {} iL3", balance.ile_balance);
}
```

##### Start Streaming Session

```rust
pub fn start_streaming_session(
    &mut self,
    user_id: String,
    track_id: String,
    artist_id: String,
) -> Result<StreamingSession, String>
```

**Parameters**:
- `user_id`: User streaming
- `track_id`: Track being played
- `artist_id`: Artist of track

**Returns**: `Result` with session ID or error

**Errors**:
- User not found
- Insufficient balance (< 1 ile)

**Example**:
```rust
match token_system.start_streaming_session(
    "user_123".to_string(),
    "track_456".to_string(),
    "artist_789".to_string(),
) {
    Ok(session) => println!("Session: {}", session.session_id),
    Err(e) => eprintln!("Error: {}", e),
}
```

##### Update Streaming Session

```rust
pub fn update_streaming_session(
    &mut self,
    session_id: &str,
) -> Result<StreamingSession, String>
```

**Parameters**:
- `session_id`: Session to update

**Returns**: Updated `StreamingSession`

**Called**: Every minute while streaming

**Example**:
```rust
// Called periodically (e.g., every 60 seconds)
match token_system.update_streaming_session(&session_id) {
    Ok(session) => println!("Charged: {} iles", session.iles_spent),
    Err(e) => eprintln!("Streaming stopped: {}", e),
}
```

##### End Streaming Session

```rust
pub fn end_streaming_session(
    &mut self,
    session_id: &str,
) -> Result<RewardDistribution, String>
```

**Parameters**:
- `session_id`: Session to end

**Returns**: `RewardDistribution` with distribution details

**Effect**: Distributes rewards, updates balances

**Example**:
```rust
let distribution = token_system.end_streaming_session(&session_id)?;
println!("Artist earned: {} iles", distribution.artist_amount);
println!("Tax: {} iles", distribution.tax_address_amount);
println!("Platform: {} iles", distribution.platform_amount);
```

##### Conversion Functions

```rust
pub fn iles_to_usd(iles: u64) -> f64
pub fn usd_to_iles(usd: f64) -> u64
```

**Examples**:
```rust
let usd = TokenSystem::iles_to_usd(5000);     // 5.0
let iles = TokenSystem::usd_to_iles(2.5);    // 2500
```

## Wallet Manager API

### Module: `src-tauri/src/wallet_manager.rs`

#### Data Structures

```rust
pub struct WalletInfo {
    pub address: String,
    pub connected: bool,
    pub network: String,
    pub balance: String, // In wei
}

pub struct TransactionInfo {
    pub tx_hash: String,
    pub from: String,
    pub to: String,
    pub amount: String,
    pub status: String,
}
```

#### Methods

##### Connect to Network

```rust
pub fn connect_to_network(&mut self, rpc_url: &str) -> Result<(), String>
```

**Parameters**:
- `rpc_url`: RPC endpoint URL

**Returns**: `Result` (Ok if connected)

**Example**:
```rust
let mut manager = WalletManager::new();
manager.connect_to_network("https://eth-mainnet.g.alchemy.com/v2/YOUR_KEY")?;
```

##### Connect Wallet (Private Key)

```rust
pub fn connect_wallet(
    &mut self,
    private_key: &str,
    chain_id: u64,
) -> Result<String, String>
```

**Parameters**:
- `private_key`: Hex-encoded private key (with 0x prefix)
- `chain_id`: Blockchain chain ID (1 for mainnet, 137 for polygon, etc.)

**Returns**: Wallet address if successful

**Example**:
```rust
let address = manager.connect_wallet(
    "0x123456789...",
    1, // Ethereum mainnet
)?;
println!("Connected: {}", address);
```

##### Connect Wallet (Mnemonic)

```rust
pub fn connect_wallet_mnemonic(
    &mut self,
    mnemonic: &str,
    path: &str,
    chain_id: u64,
) -> Result<String, String>
```

**Parameters**:
- `mnemonic`: BIP39 mnemonic phrase (12 or 24 words)
- `path`: Derivation path (e.g., "m/44'/60'/0'/0/0")
- `chain_id`: Blockchain chain ID

**Returns**: Wallet address

**Example**:
```rust
let address = manager.connect_wallet_mnemonic(
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    "m/44'/60'/0'/0/0",
    1,
)?;
```

##### Get Wallet Address

```rust
pub fn get_wallet_address(&self) -> Result<String, String>
```

**Returns**: Wallet address or error if not connected

##### Get Balance

```rust
pub async fn get_balance(&self) -> Result<String, String>
```

**Returns**: Balance in wei as string

**Example**:
```rust
let balance_wei = manager.get_balance().await?;
let balance_eth = balance_wei.parse::<f64>()? / 1e18;
```

##### Sign Message

```rust
pub fn sign_message(&self, message: &str) -> Result<String, String>
```

**Parameters**:
- `message`: Message to sign

**Returns**: Signature hex string

##### Verify Message

```rust
pub fn verify_message(
    message: &str,
    signature: &str,
    address: &str,
) -> Result<bool, String>
```

**Parameters**:
- `message`: Original message
- `signature`: Signature to verify
- `address`: Signer address

**Returns**: true if signature is valid

##### Get Network Info

```rust
pub async fn get_network_info(&self) -> Result<(u64, String), String>
```

**Returns**: Tuple of (chain_id, network_name)

**Example**:
```rust
let (chain_id, network) = manager.get_network_info().await?;
println!("Connected to: {} ({})", network, chain_id);
```

##### Check Connection

```rust
pub fn is_connected(&self) -> bool
```

##### Disconnect

```rust
pub fn disconnect(&mut self)
```

## Smart Contract ABI

### IL3Token

```solidity
// ERC20 Standard
function transfer(address to, uint256 value) public returns (bool);
function approve(address spender, uint256 value) public returns (bool);
function transferFrom(address from, address to, uint256 value) public returns (bool);
function balanceOf(address owner) public view returns (uint256);
function allowance(address owner, address spender) public view returns (uint256);
```

### StreamingRewardDistributor

```solidity
// Session Management
function recordStreamingSession(
    address user,
    address artist,
    string trackId,
    uint256 ilesSpent
) public onlyOwner returns (bytes32);

function distributeRewards(bytes32 sessionId) public onlyOwner;

// Artist Functions
function getArtistEarnings(address artist) 
    public view returns (ArtistEarnings);

function withdrawArtistEarnings() public;

// Admin Functions
function setTaxAddress(address newAddress) public onlyOwner;
function setPlatformAddress(address newAddress) public onlyOwner;
```

## Frontend Components

### WalletBalanceWidget

```rust
#[component]
pub fn WalletBalanceWidget(wallet_stats: WalletStats) -> impl IntoView
```

**Props**:
```rust
pub struct WalletStats {
    pub user_address: String,
    pub ile_balance: u64,
    pub usd_value: f64,
    pub total_spent: u64,
    pub total_earned: u64,
    pub active_streaming: bool,
    pub minutes_streamed_today: u64,
}
```

**Features**:
- Real-time balance display
- USD equivalent calculation
- Spending statistics
- Active streaming indicator

### ArtistEarningsDashboard

```rust
#[component]
pub fn ArtistEarningsDashboard(
    artist_address: String,
    total_earned: u64,
    pending_amount: u64,
    streams_count: u64,
) -> impl IntoView
```

**Features**:
- Total earnings display
- Pending withdrawal amount
- Stream count
- Withdrawal button

### WalletConnector

```rust
#[component]
pub fn WalletConnector(
    on_connect: impl Fn(String) + 'static,
    is_connected: bool,
) -> impl IntoView
```

**Features**:
- Connect button
- Connection status
- MetaMask integration

## Database Schema

### Key Tables

#### user_token_balances
```sql
id INTEGER PRIMARY KEY
user_id TEXT UNIQUE NOT NULL
wallet_address TEXT UNIQUE NOT NULL
ile_balance INTEGER DEFAULT 0
total_spent INTEGER DEFAULT 0
total_earned INTEGER DEFAULT 0
created_at TIMESTAMP
updated_at TIMESTAMP
```

#### streaming_sessions
```sql
id INTEGER PRIMARY KEY
session_id TEXT UNIQUE NOT NULL
user_id TEXT NOT NULL
artist_id TEXT NOT NULL
track_id TEXT NOT NULL
start_time TIMESTAMP NOT NULL
end_time TIMESTAMP
minutes_streamed INTEGER DEFAULT 0
iles_spent INTEGER DEFAULT 0
status TEXT DEFAULT 'active'
```

#### reward_distributions
```sql
id INTEGER PRIMARY KEY
distribution_id TEXT UNIQUE NOT NULL
session_id TEXT NOT NULL
total_amount INTEGER NOT NULL
tax_address_amount INTEGER NOT NULL
artist_amount INTEGER NOT NULL
platform_amount INTEGER NOT NULL
transaction_hash TEXT
blockchain_status TEXT
```

## Error Codes

| Code | Description |
|------|-------------|
| `USER_NOT_FOUND` | User doesn't exist |
| `INSUFFICIENT_BALANCE` | Not enough iL3 tokens |
| `SESSION_NOT_FOUND` | Streaming session doesn't exist |
| `INVALID_WALLET` | Invalid wallet address |
| `NETWORK_ERROR` | RPC connection failed |
| `SIGNATURE_INVALID` | Message signature invalid |

## Rate Limits

- Balance queries: 1000/minute per user
- Streaming updates: 60/minute per session
- Wallet connections: 10/minute per IP
- Database writes: 100/second globally

## Versioning

Current API Version: **1.0.0**

Breaking changes will bump major version (2.0.0)
New features bump minor version (1.1.0)
Bug fixes bump patch version (1.0.1)

---

For more details, see [IL3_MUZIK_DOCUMENTATION.md](./IL3_MUZIK_DOCUMENTATION.md)

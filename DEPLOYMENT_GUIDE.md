# iL3-MuziK Deployment Guide

## Prerequisites

- Node.js 18+ or Rust 1.70+
- Ethereum wallet with ETH/MATIC for gas fees
- Hardhat or Foundry (for smart contract deployment)
- Git

## Phase 1: Smart Contract Deployment

### 1.1 Setup Foundry (Recommended)

```bash
curl -L https://foundry.paradigm.xyz | bash
source $HOME/.bashrc
foundryup
```

### 1.2 Create Foundry Project

```bash
cd src-tauri
forge init --no-git
```

### 1.3 Move Contracts

```bash
cp StreamingRewardDistributor.sol src/
```

### 1.4 Create .env File

```bash
# .env
ETHEREUM_RPC_URL=https://eth-goerli.g.alchemy.com/v2/YOUR_API_KEY
PRIVATE_KEY=0xYOUR_PRIVATE_KEY
ETHERSCAN_API_KEY=YOUR_ETHERSCAN_API_KEY
```

### 1.5 Deploy IL3Token

Create `script/DeployTokens.s.sol`:

```solidity
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.0;

import "forge-std/Script.sol";
import "../src/StreamingRewardDistributor.sol";

contract DeployTokens is Script {
    function run() external {
        uint256 deployerPrivateKey = vm.envUint("PRIVATE_KEY");
        vm.startBroadcast(deployerPrivateKey);

        // Deploy token (1 billion supply)
        IL3Token token = new IL3Token(1000000000);

        vm.stopBroadcast();
    }
}
```

Deploy:

```bash
forge script script/DeployTokens.s.sol:DeployTokens --rpc-url $ETHEREUM_RPC_URL --broadcast --verify
```

### 1.6 Deploy StreamingRewardDistributor

Update deployment script:

```solidity
// Deploy distributor
StreamingRewardDistributor distributor = new StreamingRewardDistributor(
    address(token),
    0xTAX_ADDRESS,
    0xPLATFORM_ADDRESS
);

console.log("IL3Token deployed at:", address(token));
console.log("Distributor deployed at:", address(distributor));
```

### 1.7 Update Configuration

Update `il3-config.json` with deployed contract addresses:

```json
{
  "addresses": {
    "il3TokenAddress": "0xDEPLOYED_TOKEN_ADDRESS",
    "distributorAddress": "0xDEPLOYED_DISTRIBUTOR_ADDRESS",
    "taxAddress": "0xTAX_ADDRESS",
    "platformAddress": "0xPLATFORM_ADDRESS"
  }
}
```

## Phase 2: Backend Setup

### 2.1 Install Dependencies

```bash
cd src-tauri
cargo fetch
```

### 2.2 Build Backend

```bash
cargo build --release
```

### 2.3 Configure Environment

Create `.env` in `src-tauri/`:

```bash
ETHEREUM_RPC_URL=https://eth-goerli.g.alchemy.com/v2/YOUR_API_KEY
IL3_TOKEN_ADDRESS=0xDEPLOYED_TOKEN_ADDRESS
STREAMING_DISTRIBUTOR_ADDRESS=0xDEPLOYED_DISTRIBUTOR_ADDRESS
TAX_ADDRESS=0xTAX_ADDRESS
PLATFORM_ADDRESS=0xPLATFORM_ADDRESS
PRIVATE_KEY=0xYOUR_OPERATOR_PRIVATE_KEY
```

### 2.4 Initialize Database

```bash
cargo run --bin moosync -- --init-db
```

## Phase 3: Frontend Setup

### 3.1 Install Node Dependencies

```bash
npm install
```

### 3.2 Build Frontend (Development)

```bash
trunk serve
```

This starts a development server at `http://localhost:1420`

### 3.3 Build Frontend (Production)

```bash
trunk build --release
```

## Phase 4: Desktop Application

### 4.1 Install Tauri CLI

```bash
npm install --save-dev @tauri-apps/cli@latest
```

### 4.2 Development Mode

```bash
npm run tauri dev
```

### 4.3 Build Desktop App

```bash
npm run tauri build
```

Outputs:
- **Windows**: `src-tauri/target/release/bundle/msi/`
- **macOS**: `src-tauri/target/release/bundle/dmg/`
- **Linux**: `src-tauri/target/release/bundle/deb/`

## Phase 5: Testing

### 5.1 Unit Tests

```bash
cargo test
```

### 5.2 Smart Contract Tests

```bash
forge test
```

### 5.3 Integration Tests

```bash
# Start dev server
trunk serve &

# Run integration tests
npm run test
```

### 5.4 Manual Testing Checklist

- [ ] Wallet connection works
- [ ] Balance displays correctly
- [ ] Can start streaming session
- [ ] Streaming cost deducted properly (1 iL3/min)
- [ ] Session ends and rewards distributed
- [ ] Artist can view earnings
- [ ] Artist can withdraw earnings
- [ ] Transactions appear on blockchain explorer

## Phase 6: Mainnet Preparation

### 6.1 Security Audit

1. Have smart contracts audited by security firm
2. Fix any critical findings
3. Obtain audit report

### 6.2 Network Switch

1. Deploy contracts to mainnet (if audited)
2. Update `il3-config.json` to use mainnet RPC
3. Ensure sufficient liquidity for IL3 token
4. Set up monitoring and alerting

### 6.3 Gradual Rollout

1. Beta release to closed group
2. Monitor for issues and performance
3. Gradual opening to public
4. Full mainnet launch

## Monitoring & Maintenance

### Essential Monitoring

```bash
# Monitor contract events
forge logs --rpc-url $ETHEREUM_RPC_URL --follow

# Monitor token holder accounts
etherscan-cli get-balance $IL3_TOKEN_ADDRESS
```

### Regular Maintenance

- Weekly: Check for errors in logs
- Monthly: Review smart contract analytics
- Quarterly: Security review and updates

## Troubleshooting

### Issue: Wallet Connection Fails

**Solution**:
```bash
# Check RPC endpoint is working
curl -X POST $ETHEREUM_RPC_URL \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","method":"eth_chainId","params":[],"id":1}'
```

### Issue: Insufficient Gas

**Solution**:
- Estimate gas: `forge estimate-gas`
- Increase gas limit in transaction
- Check current gas prices: https://www.gasprice.io

### Issue: Streaming Session Not Ending

**Solution**:
- Check database for stuck sessions
- Manually call `end_streaming_session` via backend
- Review logs for errors

## Docker Deployment (Optional)

Create `Dockerfile`:

```dockerfile
FROM rust:latest

WORKDIR /app

COPY . .

RUN cargo build --release

EXPOSE 1420

CMD ["./target/release/il3-muzik"]
```

Build and run:

```bash
docker build -t il3-muzik:latest .
docker run -p 1420:1420 il3-muzik:latest
```

## Deployment Checklist

- [ ] Smart contracts deployed and verified
- [ ] Environment variables configured
- [ ] Database initialized
- [ ] Backend built and tested
- [ ] Frontend built and tested
- [ ] Desktop app packaged
- [ ] Security audit completed
- [ ] Monitoring and logging configured
- [ ] Documentation updated
- [ ] Release notes prepared
- [ ] Beta testing completed
- [ ] Marketing materials ready

---

**For support**: support@il3muzik.app  
**GitHub**: https://github.com/il3-muzik/deployment

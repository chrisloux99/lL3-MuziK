# iL3-MuziK Quick Start Guide

## For Users

### 1. Download and Install

Download the latest version from [il3muzik.app](https://il3muzik.app):
- **Windows**: `.msi` installer
- **macOS**: `.dmg` installer
- **Linux**: `.AppImage` or `.deb` package

### 2. Create/Connect Wallet

1. Open iL3-MuziK
2. Click "Connect Wallet" button
3. Choose connection method:
   - **MetaMask**: Browser extension
   - **Hardware Wallet**: Ledger/Trezor (via MetaMask)
   - **Mnemonic**: Import existing wallet

### 3. Buy iL3 Tokens

1. Go to "Wallet" section
2. Click "Buy iL3"
3. Select amount and payment method
4. Complete purchase (1000 iL3 = $1 USD)

### 4. Start Streaming

1. Browse or search for songs
2. Click play to start streaming
3. Your iL3 balance decreases by 1 iL3 per minute
4. Artists receive earnings in real-time

### 5. View Your Stats

- **Balance Widget**: Top of app shows current iL3 balance
- **Activity Page**: View streaming history and costs
- **Rewards**: Track artist earnings (if you're an artist)

## For Artists

### 1. Artist Registration

1. Go to Settings → Artist Profile
2. Click "Register as Artist"
3. Verify ownership of content (upload sample)
4. Set wallet address for receiving payments

### 2. Monitor Earnings

1. Open "Artist Dashboard"
2. View:
   - Total earnings (iL3)
   - Pending withdrawals
   - Stream count this month
   - Revenue by track

### 3. Withdraw Earnings

1. Go to "Artist Dashboard"
2. Click "Withdraw Now"
3. Confirm transaction in wallet
4. Earnings transferred to your wallet

### 4. Manage Your Music

1. Go to "My Music" section
2. Upload tracks or connect to distribution service
3. Set track details (title, description, cover art)
4. Track is live and available for streaming

## For Developers

### Clone Repository

```bash
git clone https://github.com/il3-muzik/il3-muzik.git
cd il3-muzik
```

### Setup Development Environment

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Node.js dependencies
npm install

# Install Tauri CLI
npm install --save-dev @tauri-apps/cli
```

### Run Development Server

```bash
# Terminal 1: Start Trunk server (frontend)
trunk serve

# Terminal 2: Start Tauri dev app (in different terminal)
npm run tauri dev
```

App opens at `http://localhost:1420` in debug window.

### Smart Contract Development

```bash
cd src-tauri

# Install Foundry (if not already)
curl -L https://foundry.paradigm.xyz | bash
foundryup

# Compile contracts
forge build

# Run tests
forge test

# Deploy to testnet
forge script script/DeployTokens.s.sol --rpc-url $GOERLI_RPC_URL --broadcast
```

### Build for Production

```bash
# Frontend
trunk build --release

# Desktop Application
npm run tauri build
```

## Token Economics Quick Reference

| Item | Details |
|------|---------|
| **1 Minute Stream** | 1 iL3 (~$0.001) |
| **10 Minutes** | 10 iL3 (~$0.01) |
| **1 Hour** | 60 iL3 (~$0.06) |
| **Per Minute Artist Earns** | 0.7 iL3 (70%) |
| **Per Minute to Tax** | 0.2 iL3 (20%) |
| **Per Minute to Platform** | 0.1 iL3 (10%) |

## Supported Networks

- ✅ Ethereum Mainnet (production)
- ✅ Polygon Mainnet (faster, cheaper)
- ✅ Goerli Testnet (testing)
- ✅ Polygon Mumbai Testnet (testing)

Switch networks in Settings → Network.

## Common Tasks

### Reset App Settings

```bash
# Clear local database and cache
rm -rf ~/.il3muzik/  # macOS/Linux
rmdir /s %APPDATA%\.il3muzik  # Windows
```

### Check Logs

```bash
# macOS/Linux
tail -f ~/.il3muzik/logs/app.log

# Windows
type %APPDATA%\.il3muzik\logs\app.log
```

### Generate Debug Report

```bash
In app: Settings → Help → Generate Debug Report
```

## Frequently Asked Questions

**Q: Is iL3-MuziK safe to use?**  
A: Yes! All wallet transactions are signed locally. We never see your private keys.

**Q: Can I use my existing MetaMask wallet?**  
A: Absolutely! Connect your existing wallet and start using immediately.

**Q: How much are gas fees?**  
A: Gas fees vary by network. Polygon is much cheaper than Ethereum Mainnet (~$0.01 vs $1+).

**Q: Can I withdraw my iL3 to an exchange?**  
A: Yes, transfer from your wallet to any exchange that supports IL3 token.

**Q: What if I run out of iL3 while streaming?**  
A: Streaming stops automatically. Your playlist continues when you buy more.

**Q: How do I verify I'm an artist?**  
A: Upload a sample of original content during artist registration.

## Getting Help

- **Documentation**: https://docs.il3muzik.app
- **Discord Community**: https://discord.gg/il3muzik
- **GitHub Issues**: https://github.com/il3-muzik/issues
- **Email Support**: support@il3muzik.app

## Reporting Bugs

Found a bug? Help us fix it:

1. Go to Settings → Report Bug
2. Describe what happened
3. Include steps to reproduce
4. Attach debug report (if possible)
5. Submit

Or report on GitHub: https://github.com/il3-muzik/il3-muzik/issues

## Security Tips

🔒 **Protect Your Wallet**:
- Never share your private key or mnemonic
- Use a hardware wallet for large amounts
- Enable transaction signing alerts
- Verify contract addresses on block explorer

---

**Version**: 1.0.0  
**Last Updated**: February 17, 2026  
**Website**: https://il3muzik.app

<img align="left" width="130" height="130" src="extras/banner_logo.png" alt="il3-muzik logo">

# iL3-MuziK 🎵

[![Build Status](https://github.com/il3-muzik/il3-muzik/actions/workflows/build.yaml/badge.svg)](https://github.com/il3-muzik/il3-muzik/actions)
[![Discord](https://img.shields.io/badge/iL3_MuziK-%237289DA.svg?style=fsocial&logo=discord&logoColor=white)](https://discord.gg/il3muzik)
[![Docs](https://img.shields.io/badge/Docs-Read%20Here-blue)](./IL3_MUZIK_DOCUMENTATION.md)
[![License](https://img.shields.io/badge/License-GPLv3-blue.svg)](./COPYING)

<br/>

#### iL3-MuziK: Decentralized Music Streaming with OnChain Rewards

**Stream music with blockchain-backed payments. Artists earn 70% instantly. No intermediaries.**

## ✨ Features

### 🎧 Music Streaming
- Stream millions of songs across multiple providers
- Offline download support
- High-quality audio
- Beautiful, intuitive interface

### 💰 Blockchain-Based Rewards
- Pay with iL3 tokens (1000 iL3 = $1 USD)
- 1 iL3 = 1 minute of streaming
- Real-time artist earnings
- Transparent reward distribution

### 🎯 Smart Reward Distribution
- **70%** to artists
- **20%** to tax/operations
- **10%** to platform development

### 🔐 Web3 Integration
- Connect MetaMask or hardware wallets
- Self-custodied transactions
- Secure, private key never exposed
- Multi-chain support (Ethereum, Polygon, etc.)

### 🎨 Artist Management
- Artist dashboard with earnings tracking
- Withdrawal management
- Performance analytics
- Verification badges

### 🌍 Multi-Chain Support
- Ethereum Mainnet
- Polygon (low fees)
- Testnet support for development
- More chains coming soon

### 🛠️ Developer-Friendly
- Open-source architecture
- Extension API for custom integrations
- Smart contract source code included
- Comprehensive API documentation

## 🚀 Quick Start

### For Users

```bash
# Download and install from official website
https://il3muzik.app

# Or build from source
git clone https://github.com/il3-muzik/il3-muzik.git
cd il3-muzik
npm install
npm run tauri dev
```

See [QUICKSTART.md](./QUICKSTART.md) for detailed instructions.

### For Developers

```bash
# Setup development environment
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
npm install
npm install --save-dev @tauri-apps/cli

# Start development server
trunk serve &       # Terminal 1: Frontend
npm run tauri dev   # Terminal 2: Desktop app
```

See [DEPLOYMENT_GUIDE.md](./DEPLOYMENT_GUIDE.md) for deployment instructions.

## 📊 Token Economics

| Metric | Value |
|--------|-------|
| **Token Name** | iL3 |
| **Decimals** | 18 |
| **Streaming Cost** | 1 iL3 per minute |
| **USD Equivalent** | 1000 iL3 = $1 |
| **Artist Reward** | 0.7 iL3 per minute (70%) |
| **Platform Fee** | 0.1 iL3 per minute (10%) |
| **Tax/Operations** | 0.2 iL3 per minute (20%) |

## 🏗️ Architecture

### Frontend
- **Framework**: Leptos (Rust WASM)
- **Styling**: SCSS
- **Wallet**: ethers.js + MetaMask

### Backend
- **Language**: Rust
- **Framework**: Tauri
- **Database**: SQLite
- **Blockchain**: Ethers-rs + Smart Contracts

### Smart Contracts
- **IL3Token.sol**: ERC-20 token
- **StreamingRewardDistributor.sol**: Reward distribution logic

## 🔗 Links

- **Website**: https://il3muzik.app
- **Documentation**: [IL3_MUZIK_DOCUMENTATION.md](./IL3_MUZIK_DOCUMENTATION.md)
- **Quick Start**: [QUICKSTART.md](./QUICKSTART.md)
- **Deployment Guide**: [DEPLOYMENT_GUIDE.md](./DEPLOYMENT_GUIDE.md)
- **GitHub**: https://github.com/il3-muzik/il3-muzik
- **Discord**: https://discord.gg/il3muzik
- **Email**: support@il3muzik.app

## 🛠️ Technology Stack

| Component | Technology |
|-----------|-----------|
| Frontend | Leptos + WASM |
| Backend | Rust + Tauri |
| Database | SQLite |
| Blockchain | Ethereum/Polygon |
| Smart Contracts | Solidity |
| Package Manager | Cargo + npm |
| Build Tool | Trunk + Tauri CLI |

## 💾 System Requirements

- **OS**: Windows 10+, macOS 10.15+, or Linux (Ubuntu 20.04+)
- **RAM**: 2GB minimum, 4GB recommended
- **Storage**: 500MB for installation
- **Wallet**: MetaMask or compatible Ethereum wallet

## 📥 Installation

### Pre-built Binaries

Download from [il3muzik.app/download](https://il3muzik.app/download):
- **Windows**: `.msi` installer
- **macOS**: `.dmg` installer  
- **Linux**: `.AppImage` or `.deb` package

### From Source

```bash
git clone https://github.com/il3-muzik/il3-muzik.git
cd il3-muzik
npm install
npm run tauri build
```

## 📖 Documentation

- [IL3_MUZIK_DOCUMENTATION.md](./IL3_MUZIK_DOCUMENTATION.md) - Complete technical documentation
- [QUICKSTART.md](./QUICKSTART.md) - User and developer quick start guide
- [DEPLOYMENT_GUIDE.md](./DEPLOYMENT_GUIDE.md) - Smart contract and app deployment
- [Smart Contract Code](./src-tauri/StreamingRewardDistributor.sol) - Solidity contracts

## 🧪 Testing

```bash
# Unit tests
cargo test

# Smart contract tests
cd src-tauri && forge test

# Integration tests
npm run test
```

## 🤝 Contributing

We welcome contributions! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit changes (`git commit -m 'Add amazing feature'`)
4. Push to branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

See [CONTRIBUTING.md](./CONTRIBUTING.md) for guidelines.

## 🐛 Bug Reports

Found a bug? Report it on [GitHub Issues](https://github.com/il3-muzik/il3-muzik/issues) or in the app (Settings → Report Bug).

## 📄 License

This project is licensed under the GNU General Public License v3.0 - see [COPYING](./COPYING) file for details.

## ⚠️ Disclaimer

**Use at your own risk.** While we strive for security, always verify smart contract addresses and test on testnet first. Never share your private keys.

## 🙏 Acknowledgments

- Original music player: [Moosync](https://moosync.app)
- Built with: Rust, Leptos, Tauri, Solidity
- Powered by: Ethereum + Polygon

## 📞 Support

- **Discord**: https://discord.gg/il3muzik
- **Email**: support@il3muzik.app
- **Twitter**: [@il3muzik](https://twitter.com/il3muzik)

---

**Version**: 1.0.0  
**Status**: Beta  
**Last Updated**: February 17, 2026  

**Made with ❤️ for music and web3**

## Building from source

TODO

## Contributors ✨

Thanks goes to these wonderful people ([emoji key](https://allcontributors.org/docs/en/emoji-key)):

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tr>
    <td align="center"><a href="https://github.com/Mercyssh"><img src="https://avatars.githubusercontent.com/u/41297391?v=4?s=100" width="100px;" alt=""/><br /><sub><b>Ohm</b></sub></a><br /><a href="#design-Mercyssh" title="Design">🎨</a></td>
    <td align="center"><a href="http://androbuddy.github.io/studio-wingress"><img src="https://avatars.githubusercontent.com/u/28799675?v=4?s=100" width="100px;" alt=""/><br /><sub><b>Anirudh</b></sub></a><br /><a href="#design-AndroBuddy" title="Design">🎨</a></td>
    <td align="center"><a href="https://github.com/Ovenoboyo"><img src="https://avatars.githubusercontent.com/u/36789504?v=4?s=100" width="100px;" alt=""/><br /><sub><b>Sahil Gupte</b></sub></a><br /><a href="https://github.com/Moosync/Moosync/commits?author=Ovenoboyo" title="Code">💻</a></td>
  </tr>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->

This project follows the [all-contributors](https://github.com/all-contributors/all-contributors) specification. Contributions of any kind welcome!

## Donations

| Cryptocurrency | Address |
| --- | --- |
| Bitcoin (BTC) | bc1qhcywctcy4exkcdd726d2lxkwaluqwgym0ynf9j |
| Ethereum (ETH)| 0x0AFaCe6031e2fBe54D2fBF493310C0f5C3Cef677 |
| Dogecoin (DOGE) | bc1qhcywctcy4exkcdd726d2lxkwaluqwgym0ynf9j |
| Litecoin (LTC) | LLkim24N5yduBbXiFaLMbUeUwmyZ9VUQt7 |
| Polygon (MATIC) | 0x0AFaCe6031e2fBe54D2fBF493310C0f5C3Cef677 |
| Tether USD (USDT) | 0x0AFaCe6031e2fBe54D2fBF493310C0f5C3Cef677 |
| USD coin (USDC) | 0x0AFaCe6031e2fBe54D2fBF493310C0f5C3Cef677 |

## TODO
- Preferences
  - Clear queue before adding playlist
- System theme fetch
- Optimize cloning in leptos
- Optimize DB queries
- clear thumbnails on song removal
- remove songs on path removal

- hide everything technical
- settings is 3/4th of the width
- song paths have alternating light-dark colors
- song paths icons shuold be everywhere
- multi-select tooltip on selecting one song on cursor (first n times)
- change add to queue icon
- Show a not logged in prompt in search (opens up spotify login flow)
- ^ do this everywhere theres a spotify tab
- Show accounts icon on right-most
- artists as circle
- overhaul search artists
- If loading takes more than n-secs (show popup)
- change sort icon (filter icon)
- add ascending/descending under filter
- show lyrics button
- Rename handleCustomRequest to handleStreamRequest or something sensible

- Disable support for user installed extensions
- Titles to releases / more details
- Plugin repos for extensions
- Support headers in custom requests

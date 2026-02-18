# Contributing to iL3-MuziK

Thank you for your interest in contributing to iL3-MuziK! We welcome contributions from the community. This guide will help you get started.

## 🚀 Getting Started

### 1. Fork & Clone

```bash
git clone https://github.com/YOUR_USERNAME/il3-muzik.git
cd il3-muzik
git remote add upstream https://github.com/il3-muzik/il3-muzik.git
```

### 2. Create a Branch

```bash
git checkout -b feature/your-feature-name
# or for bug fixes
git checkout -b fix/issue-description
```

### 3. Set Up Development Environment

```bash
# Install dependencies
npm install
cargo fetch

# Run development server
trunk serve &
npm run tauri dev
```

## 📝 Contribution Types

### 🐛 Bug Reports

Found a bug? Open an issue with:
- **Title**: Clear description of bug
- **Reproduction Steps**: How to reproduce
- **Expected Behavior**: What should happen
- **Actual Behavior**: What actually happens
- **Environment**: OS, Rust version, Node version
- **Attachments**: Screenshots, logs, debug report

### ✨ Feature Requests

Proposing a new feature?
- **Title**: Feature name
- **Description**: What problem does it solve?
- **Use Case**: How would users benefit?
- **Implementation Ideas**: Any technical thoughts?
- **Potential Impact**: How does it affect performance/security?

### 💻 Code Contributions

Want to submit code?

#### 1. Pick an Issue
- Look for issues labeled `good-first-issue`, `help-wanted`, or `enhancement`
- Comment on the issue to claim it
- For major changes, discuss in the issue first

#### 2. Create a Feature Branch

```bash
git checkout -b feature/issue-123-description
```

#### 3. Make Your Changes

**Code Style**:
- Follow Rust conventions (use `rustfmt`)
- Use `cargo fmt` before committing
- Run `cargo clippy` to check for issues

```bash
cargo fmt --all
cargo clippy --all -- -D warnings
```

**Commit Messages**:
- Use clear, descriptive messages
- Reference issue numbers: `Fix #123: Description`
- Keep commits atomic (one logical change per commit)

**Examples**:
```bash
git commit -m "feat: Add wallet balance display - Closes #123"
git commit -m "fix: Correct reward calculation for partial minutes"
git commit -m "docs: Update deployment guide"
```

#### 4. Test Your Changes

```bash
# Run tests
cargo test

# For smart contracts
cd src-tauri && forge test

# Manual testing
# Run the app and test your feature
npm run tauri dev
```

#### 5. Update Documentation

- Update README.md if adding features
- Update IL3_MUZIK_DOCUMENTATION.md for technical changes
- Add comments to complex code sections

#### 6. Push & Create PR

```bash
git push origin feature/issue-123-description
```

Then create a Pull Request on GitHub with:
- **Title**: Clear description
- **Description**: What changes were made and why
- **References**: Link to related issues (#123)
- **Screenshots**: For UI changes
- **Testing**: How was this tested?

## 📋 Pull Request Guidelines

### Before Submitting

- [ ] Tests pass: `cargo test`
- [ ] Code formatted: `cargo fmt --all`
- [ ] No clippy warnings: `cargo clippy --all`
- [ ] Documentation updated
- [ ] Commit messages are clear
- [ ] No breaking changes (or documented)

### PR Template

```markdown
## Description
Brief description of changes

## Type of Change
- [ ] Bug fix
- [ ] New feature
- [ ] Documentation
- [ ] Performance improvement

## Related Issue
Closes #123

## Changes Made
- Change 1
- Change 2
- Change 3

## Testing
How was this tested?

## Screenshots (if applicable)
[Add screenshots here]

## Checklist
- [ ] Tests pass
- [ ] Documentation updated
- [ ] No breaking changes
```

## 🏗️ Project Structure

```
il3-muzik/
├── src/                    # Frontend (Leptos/Rust)
│   ├── components/        # UI components
│   ├── pages/            # Page components
│   ├── store/            # State management
│   └── utils/            # Utilities
├── src-tauri/            # Backend (Rust)
│   ├── src/
│   │   ├── token_system.rs      # Token logic
│   │   └── wallet_manager.rs    # Wallet integration
│   ├── StreamingRewardDistributor.sol  # Smart contract
│   └── database/         # Database schema
├── styles/               # SCSS stylesheets
├── IL3_MUZIK_DOCUMENTATION.md
├── DEPLOYMENT_GUIDE.md
└── README.md
```

## 🛠️ Development Workflow

### Working on Features

1. **Create a feature module**:
```rust
// src-tauri/src/my_feature.rs
pub struct MyFeature;

impl MyFeature {
    pub fn new() -> Self {
        MyFeature
    }
}
```

2. **Add tests**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_feature() {
        let feature = MyFeature::new();
        assert!(true); // Add real test
    }
}
```

3. **Export from lib**:
```rust
// src-tauri/src/lib.rs
pub mod my_feature;
```

### Working on Smart Contracts

1. **Create contract**:
```solidity
// src-tauri/MyContract.sol
pragma solidity ^0.8.0;

contract MyContract {
    // Implementation
}
```

2. **Add tests**:
```solidity
// test/MyContract.t.sol
pragma solidity ^0.8.0;

import "forge-std/Test.sol";
import "../src/MyContract.sol";

contract MyContractTest is Test {
    MyContract contract;

    function setUp() public {
        contract = new MyContract();
    }

    function test_example() public {
        // Test code
    }
}
```

3. **Run tests**:
```bash
forge test
```

## 📚 Documentation Standards

### Code Comments

```rust
/// Summary of what this function does
/// 
/// # Arguments
/// * `arg1` - Description of arg1
///
/// # Returns
/// Description of return value
///
/// # Example
/// ```
/// let result = my_function(value);
/// assert_eq!(result, expected);
/// ```
pub fn my_function(arg1: Type) -> ReturnType {
    // Implementation
}
```

### Changelog Entries

Add entry to `CHANGELOG.md`:
```
## [1.0.1] - 2026-02-18

### Added
- New feature description

### Fixed
- Bug fix description

### Changed
- Change description
```

## 🔐 Security Considerations

- Never commit private keys or sensitive data
- Use environment variables for secrets
- Follow OWASP guidelines for web security
- Review smart contract security best practices
- Test with multiple wallet types
- Document security assumptions

## ⚖️ License

By contributing, you agree that your contributions will be licensed under the GNU General Public License v3.0.

## 🎯 Development Tips

### Useful Commands

```bash
# Format code
cargo fmt --all

# Check for issues
cargo clippy --all

# Run tests
cargo test

# Build release
npm run tauri build

# Check git status
git status

# View recent commits
git log --oneline -n 10
```

### Debugging

```bash
# Enable debug logging
RUST_LOG=debug npm run tauri dev

# Check app logs
~/.il3muzik/logs/app.log

# View blockchain logs
forge logs --rpc-url $RPC_URL --follow
```

### Performance Testing

```bash
# Benchmark code
#[bench]
fn benchmark_streaming(b: &mut Bencher) {
    b.iter(|| streaming_session_update());
}

# Run benchmarks
cargo bench
```

## 🤝 Community Guidelines

- Be respectful and inclusive
- Follow our Code of Conduct
- Help others and answer questions
- Share knowledge and best practices
- Give credit to contributors
- Report issues respectfully

## 📞 Getting Help

- **Issues**: Use GitHub Issues for bugs/features
- **Discussions**: Use GitHub Discussions for questions
- **Discord**: Join our Discord for community chat
- **Email**: support@il3muzik.app for urgent matters

## 🎉 Recognition

Contributors are recognized in:
- CONTRIBUTORS.md file
- GitHub contributors page
- Release notes
- Discord community

## 📊 Contribution Levels

### Level 1: Small Contributions
- Documentation updates
- Bug fixes
- Code style improvements
- Example code

### Level 2: Medium Contributions
- New features
- Performance improvements
- Refactoring
- Test coverage

### Level 3: Major Contributions
- Major feature implementation
- Architecture changes
- Smart contract audits
- Governance

## ✅ Contribution Checklist

Before submitting your PR, verify:

- [ ] Fork is up to date with upstream
- [ ] Branch is based on latest `main`
- [ ] Changes are focused on one issue
- [ ] Code follows project style
- [ ] Tests added/updated
- [ ] Documentation updated
- [ ] No merge conflicts
- [ ] Commit messages are clear
- [ ] PR description is complete
- [ ] No breaking changes (or documented)
- [ ] Security implications considered
- [ ] Performance impact assessed

## 🚀 Advanced Contributing

### Creating a Plugin

```rust
// plugins/my_plugin/src/lib.rs
use il3_muzik_api::Plugin;

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn name(&self) -> &str {
        "My Plugin"
    }

    fn execute(&self) {
        // Plugin logic
    }
}
```

### Adding a New Blockchain Network

1. Update `wallet_manager.rs` network detection
2. Add to `il3-config.json`
3. Deploy contracts to new network
4. Test extensively
5. Document in deployment guide

## 📖 Additional Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Tauri Documentation](https://tauri.app/docs/)
- [Leptos Documentation](https://leptos.dev/)
- [Solidity Documentation](https://docs.soliditylang.org/)
- [Ethers.rs Book](https://ethers.rs/)

---

## Questions?

Feel free to reach out:
- 💬 Discord: https://discord.gg/il3muzik
- 📧 Email: support@il3muzik.app
- 🐙 GitHub Issues: https://github.com/il3-muzik/il3-muzik/issues

**Thank you for contributing to iL3-MuziK!** 🎵

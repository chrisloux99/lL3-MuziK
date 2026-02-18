# iL3-MuziK Base Mini App Integration Guide

## Overview

iL3-MuziK is now integrated as a **Farcaster Mini App** on the Base app, allowing users to:
- Stream music directly within Base
- Connect Farcaster accounts with verified addresses
- Earn and spend iL3 tokens
- Share streaming activity to their Farcaster cast
- Manage earnings directly from the Mini App

## Architecture

```
Base App (iOS/Android)
    ↓
Farcaster Mini App SDK
    ↓
iL3-MuziK (Web App)
    ├── BaseAppInitializer (Leptos Component)
    ├── BaseAppManager (Rust Backend)
    └── Token System Integration
```

## Key Components

### 1. Frontend Components

#### BaseAppInitializer
- Initializes the Farcaster Mini App SDK
- Manages SDK ready state
- Provides context to child components

```rust
<BaseAppInitializer>
  <App />
</BaseAppInitializer>
```

#### FarcasterUserInfo
- Displays connected user information
- Shows Farcaster ID and verified addresses
- Updates when user context changes

#### MiniAppStatus
- Shows initialization status
- Displays connection state
- Reports errors if initialization fails

#### MiniAppActions
- Provides buttons for Mini App actions
- Share cast functionality
- Transaction triggering
- Account linking

### 2. Backend Module

#### BaseAppManager (`src-tauri/src/base_app.rs`)
- Manages SDK lifecycle
- Handles Farcaster context
- Manages verified addresses
- Provides transaction interface

**Key Methods**:
```rust
pub async fn initialize(&mut self) -> Result<(), String>
pub async fn signal_ready(&self) -> Result<(), String>
pub fn get_user_context(&self) -> Option<BaseAppContext>
pub fn get_verified_addresses(&self) -> Vec<String>
pub fn get_primary_address(&self) -> Option<String>
pub async fn trigger_transaction(...) -> Result<String, String>
pub async fn share_cast(...) -> Result<(), String>
```

### 3. Configuration

#### Manifest File (`.well-known/farcaster.json`)
Located at: `https://il3muzik.app/.well-known/farcaster.json`

Contains:
- Account association credentials
- App metadata and branding
- Webhook configuration
- Category and tags

#### HTML Metadata (`index.html`)
- `fc:miniapp` meta tag for rich embeds
- Open Graph tags for sharing
- Twitter Card tags for social media

## Setup & Deployment

### Step 1: Install Dependencies

```bash
npm install
# Installs @farcaster/miniapp-sdk and other dependencies
```

### Step 2: Development

```bash
npm run dev
# Starts Trunk dev server at http://localhost:1420
```

### Step 3: Test Locally

Use Base Build preview tool:
1. Navigate to https://www.base.dev/preview
2. Enter `localhost:1420` (with ngrok tunnel for remote testing)
3. Click "Launch" to test Mini App

### Step 4: Deploy to Production

```bash
npm run build
npm run tauri:build
```

Ensure manifest is accessible at:
```
https://il3muzik.app/.well-known/farcaster.json
```

### Step 5: Generate Account Association

1. Deploy all changes to production
2. Go to https://www.base.dev/preview?tab=account
3. Enter your domain: `il3muzik.app`
4. Click "Verify" and follow instructions
5. Copy the generated `accountAssociation` fields
6. Paste into `.well-known/farcaster.json`
7. Redeploy manifest file

### Step 6: Publish

Create a post in the Base app with your app URL to publish:
```
Check out iL3-MuziK! Stream music and earn crypto rewards.
https://il3muzik.app
```

## Integration with iL3 Token System

### Automatic Features

When running as a Mini App:

1. **Automatic Wallet Connection**
   - Uses Farcaster verified addresses
   - Falls back to MetaMask for additional wallets
   - No manual wallet entry needed

2. **Seamless Token Distribution**
   - Rewards sent to verified addresses
   - Can withdraw directly in Mini App
   - Transaction receipt shared in Farcaster

3. **Social Features**
   - Share streaming activity as casts
   - Tag artists for discovery
   - Leaderboards and social challenges

4. **Quick Transactions**
   - One-tap purchases via Mini App SDK
   - No external wallet switching
   - Receipt shown in Base app

## SDK Methods Available

### Actions
```typescript
// Signal app is ready
await sdk.actions.ready();

// Share to Farcaster
await sdk.actions.shareCast(text, embedUrl);

// Send transaction
await sdk.actions.sendTransaction({
  to: recipientAddress,
  value: amount,
  data: encodedData
});

// Link additional account
await sdk.actions.linkAccount(type, identifier);
```

### Context
```typescript
// Get user Farcaster ID
const fid = sdk.context.user.fid;

// Get verified addresses
const addresses = sdk.context.user.verifiedAccounts;

// Get user profile
const profile = sdk.context.user.profile;
```

### Notifications
```typescript
// Subscribe to Farcaster activity
sdk.on('cast_created', (cast) => {
  // Handle new cast
});
```

## Styling Considerations

### Mini App Specific Styles

```scss
// Only apply when in Mini App context
@media (prefers-color-scheme: dark) {
  body {
    background: #000;
    color: #fff;
  }
}

// Safe area for notches/rounded corners
body {
  padding-left: env(safe-area-inset-left);
  padding-right: env(safe-area-inset-right);
  padding-top: env(safe-area-inset-top);
  padding-bottom: env(safe-area-inset-bottom);
}
```

### Responsive Design

- **Mobile-first**: Design for 375px width (iPhone SE)
- **Portrait**: Primary layout
- **Landscape**: Supported but not required
- **Safe areas**: Respect notches and rounded corners

## Testing Checklist

- [ ] App loads in Base Build preview
- [ ] `fc:miniapp` metadata is correct
- [ ] User context loads properly
- [ ] Farcaster ID displays correctly
- [ ] Verified addresses show
- [ ] Streaming works with correct costs
- [ ] Token balance updates in real-time
- [ ] Share cast functionality works
- [ ] Transactions complete successfully
- [ ] Withdrawal process completes
- [ ] Error states display properly
- [ ] Loading states show correctly
- [ ] Mobile layout is responsive
- [ ] Safe areas are respected

## Troubleshooting

### App Won't Load
1. Check if manifest is accessible
2. Verify `fc:miniapp` metadata is present
3. Check browser console for errors
4. Ensure CORS headers are correct

### User Context Not Loading
1. Verify running in Base app or preview
2. Check SDK initialization in useEffect
3. Verify `sdk.actions.ready()` is called
4. Check network tab for SDK script loading

### Transaction Fails
1. Check gas prices
2. Verify wallet has sufficient balance
3. Check contract allowance for token spending
4. Verify transaction data is properly encoded

### Share Functionality Not Working
1. Verify SDK initialized properly
2. Check Farcaster API connectivity
3. Verify user has permission to cast
4. Check content meets Farcaster guidelines

## Performance Optimization

### Loading
- Use code splitting for large components
- Lazy load heavy modules
- Preload critical resources
- Cache manifest file

### Runtime
- Minimize SDK calls
- Batch state updates
- Use virtual scrolling for lists
- Optimize re-renders with memo

### Network
- Use service workers for offline support
- Cache API responses
- Compress assets
- Use CDN for static files

## Security

### Private Key Safety
- Never expose private keys in Mini App
- Use Farcaster verified addresses only
- Transactions signed server-side when possible
- All wallet operations go through Base SDK

### Data Privacy
- Don't store sensitive data locally
- Use HTTPS only
- Verify manifest signatures
- Validate all user inputs

### Smart Contract Security
- Always verify contract addresses
- Check contract ABI matches deployment
- Use timelock for critical functions
- Test all interactions on testnet first

## Monitoring & Analytics

### Key Metrics
- App launch count (from Base)
- User retention
- Transaction success rate
- Error rates and types
- Performance metrics (load time, etc.)

### Logging
```typescript
// Log important events
sdk.on('event', (data) => {
  analytics.track('mini_app_event', data);
});
```

## Future Enhancements

### Phase 2 (Post-Launch)
- [ ] Push notifications from Base
- [ ] Advanced sharing features
- [ ] Playlist collaboration
- [ ] Real-time leaderboards

### Phase 3 (Community)
- [ ] User-generated playlists
- [ ] Artist verification badges
- [ ] NFT achievements
- [ ] Creator fund integration

### Phase 4 (Advanced)
- [ ] Cross-app interactions
- [ ] DeFi integrations
- [ ] Governance participation
- [ ] Multi-chain support

## Support & Resources

### Documentation
- [Base Mini Apps Docs](https://docs.base.org/mini-apps)
- [Farcaster SDK Docs](https://docs.farcaster.xyz)
- [iL3-MuziK Technical Docs](./IL3_MUZIK_DOCUMENTATION.md)

### Community
- Discord: https://discord.gg/il3muzik
- GitHub: https://github.com/il3-muzik/il3-muzik
- Twitter: [@il3muzik](https://twitter.com/il3muzik)

### Deployment Help
- Base Support: https://base.org/support
- Farcaster Help: https://warpcast.com/~/invite-page

---

**Version**: 1.0.0  
**Last Updated**: February 17, 2026  
**Status**: Ready for Deployment

Made with ❤️ for Base and Farcaster community

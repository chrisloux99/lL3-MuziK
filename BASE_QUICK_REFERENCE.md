# iL3-MuziK Base Mini App - Quick Reference

## Production URLs

### Main App
```
https://il3muzik.app
```

### Manifest
```
https://il3muzik.app/.well-known/farcaster.json
```

### API Endpoint
```
https://api.il3muzik.app/webhook
```

---

## Important Base Build Links

### Preview Tool
Visit to test your app:
```
https://www.base.dev/preview
```

### Account Association Tool
Visit to generate credentials:
```
https://www.base.dev/preview?tab=account
```

---

## Manifest File Location

**Local Path**:
```
public/.well-known/farcaster.json
```

**File Structure**:
```
public/
├── .well-known/
│   └── farcaster.json
```

---

## App Configuration (Current Values)

| Field | Value |
|-------|-------|
| App Name | iL3-MuziK |
| Category | music |
| Tagline | Stream, Earn, Own |
| Subtitle | Decentralized Music with OnChain Rewards |
| Description | Stream music and earn crypto rewards. Artists get 70% instantly on every stream. |
| Home URL | https://il3muzik.app |
| Icon URL | https://il3muzik.app/icon-192x192.png |
| Splash Image | https://il3muzik.app/splash.png |
| Splash Color | #667eea |
| Hero Image | https://il3muzik.app/hero.png |
| OG Image | https://il3muzik.app/og-image.png |
| Primary Category | music |
| Tags | music, streaming, crypto, rewards, web3, blockchain |

---

## Account Association Credentials (To Be Generated)

These need to be generated after deployment using the Base Build tool.

### Generation Steps:

1. Go to: https://www.base.dev/preview?tab=account
2. Enter domain: `il3muzik.app`
3. Click "Submit"
4. Click "Verify"
5. Sign with Base Account
6. Copy credentials

### Where to Paste:

File: `public/.well-known/farcaster.json`

```json
{
  "accountAssociation": {
    "header": "PASTE_HERE",
    "payload": "PASTE_HERE",
    "signature": "PASTE_HERE"
  },
  "miniapp": { ... }
}
```

---

## Required Assets (Checklist)

### Image Assets
- [ ] Icon: `https://il3muzik.app/icon-192x192.png` (192x192)
- [ ] Splash Image: `https://il3muzik.app/splash.png` (540x720 recommended)
- [ ] Hero Image: `https://il3muzik.app/hero.png` (1200x630 recommended)
- [ ] Embed Image: `https://il3muzik.app/embed-image.png` (1200x630)
- [ ] OG Image: `https://il3muzik.app/og-image.png` (1200x630)
- [ ] Screenshots: 3x at `https://il3muzik.app/screenshots/screenshot1.png` etc.

### File Locations
- [ ] Manifest: `public/.well-known/farcaster.json`
- [ ] Metadata: `index.html` (lines 28-43)
- [ ] Components: `src/components/base_mini_app.rs`
- [ ] Backend Manager: `src-tauri/src/base_app.rs`

---

## Deployment Command Sequence

### Build Production Bundle
```bash
npm run build
```

### Build Tauri Desktop App (Optional)
```bash
npm run tauri build --release
```

### Verify Deployment
```bash
# Check manifest
curl https://il3muzik.app/.well-known/farcaster.json | jq .

# Check app loads
curl https://il3muzik.app | head -20

# Check status
curl -I https://il3muzik.app
```

---

## Testing in Base Build Preview

1. Go to: https://www.base.dev/preview
2. Enter: `il3muzik.app`
3. Check these tabs:
   - **Embeds**: Shows how card appears in Farcaster
   - **Metadata**: Shows all manifest fields
   - **Account Association**: Shows credential status
4. Click **"Launch"** button to test app

### What to Look For

- ✅ App loads without errors
- ✅ Console shows: `✓ iL3-MuziK Mini App ready signal sent!`
- ✅ User context loads: `✓ iL3-MuziK initialized for FID: {number}`
- ✅ UI renders correctly
- ✅ All buttons are clickable
- ✅ Safe areas respected on notched devices

---

## After Publishing

### Social Media Post Example

```
🎵 Introducing iL3-MuziK!

Stream music and earn crypto rewards.
Artists get 70% on every stream instantly.

✨ Features:
• Decentralized streaming
• OnChain rewards (1000 iL3 = $1)
• Artist-first platform
• Multi-chain support

Launch on Base →
https://il3muzik.app

#baseapp #miniapp #music #web3
```

### Announcements

**Discord**: 
- Channel: #announcements
- Content: Link to iL3-MuziK, call-to-action

**Twitter**:
- Tag: @il3muzik
- Hashtags: #baseapp #miniapp #music #web3 #blockchain

**Medium** (Optional):
- Title: "Introducing iL3-MuziK: Decentralized Music Streaming on Base"
- Content: Full feature explanation, blockchain integration details

---

## Troubleshooting

### Manifest Not Loading
- Check URL: https://il3muzik.app/.well-known/farcaster.json
- Check CORS headers are set
- Verify file exists on server

### SDK Not Available
- App must run in Base Mini App context
- Check console for: `⚠ SDK not available - app must run in Base Mini App context`
- Works only in Base app, not in browser

### Account Association Not Verifying
- Ensure app is deployed to production
- Ensure manifest is publicly accessible
- Try refreshing Base Build tool
- Check that domain matches exactly (no www)

### Images Not Showing
- Verify all URLs are public and accessible
- Check image dimensions are correct
- Verify HTTPS and no mixed content
- Use browser DevTools to check 404s

---

## Performance Targets

- ⚡ Load time: < 3 seconds
- 📱 Mobile Lighthouse: > 75
- 🖥️ Desktop Lighthouse: > 80
- 🎨 First Contentful Paint: < 1.5s
- ⚙️ Time to Interactive: < 3s
- 👁️ Cumulative Layout Shift: < 0.1

---

## Monitoring Dashboard (After Launch)

Track these metrics:

1. **User Metrics**
   - Daily Active Users (DAU)
   - Monthly Active Users (MAU)
   - Average session length

2. **Technical Metrics**
   - Error rate (target: < 0.1%)
   - API response time (target: < 200ms)
   - Database latency (target: < 50ms)

3. **Business Metrics**
   - Streaming sessions
   - Rewards distributed
   - Artist earnings
   - Platform revenue

4. **Community Metrics**
   - Social mentions
   - Support tickets
   - User feedback/ratings
   - Shares/engagement

---

## Contacts & Resources

| Resource | Link |
|----------|------|
| Base Documentation | https://docs.base.org |
| Farcaster Docs | https://docs.farcaster.xyz |
| Mini App SDK Repo | https://github.com/farcasterxyz/miniapp-sdk |
| Base Build Tool | https://www.base.dev/preview |
| iL3-MuziK Repo | https://github.com/il3muzik/il3-muzik |

---

**Status**: Production Ready  
**Domain**: il3muzik.app  
**Last Updated**: February 17, 2026  
**Next Step**: Deploy to production & test in Base Build

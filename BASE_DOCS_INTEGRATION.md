# iL3-MuziK Base Mini App - Official Docs Integration

This document maps the official Base Mini App integration process to iL3-MuziK specific configuration.

Reference: https://docs.base.org/mini-apps/migrating-existing-apps

---

## Step 1: ✅ Add the MiniApp SDK

**Status**: COMPLETE

The @farcaster/miniapp-sdk is installed in [package.json](package.json):

```json
"dependencies": {
    "@farcaster/miniapp-sdk": "^0.2.0"
}
```

**Install (if needed)**:
```bash
npm install @farcaster/miniapp-sdk
```

---

## Step 2: ✅ Trigger App Display

**Status**: COMPLETE

The app calls `sdk.actions.ready()` when initialized. This is implemented in [src/components/base_mini_app.rs](src/components/base_mini_app.rs).

**Current Implementation**:
- `BaseAppInitializer` component mounts on app load
- Calls `sdk.actions.ready()` via JavaScript FFI
- Extracts user context (FID, username, verified addresses)
- Sets `MiniAppReadyState` when ready

**Key Code**:
```rust
// Call sdk.actions.ready() to signal app is ready
if let Ok(promise) = js_sys::Reflect::apply(...) {
    let _result = wasm_bindgen_futures::JsFuture::from(
        js_sys::Promise::resolve(&promise),
    ).await;
    web_sys::console::log_1(&"✓ iL3-MuziK Mini App ready signal sent!".into());
}
```

**Verification**:
- Check browser console for: `✓ iL3-MuziK Mini App ready signal sent!`
- Check console for: `✓ iL3-MuziK initialized for FID: {user_fid}`

---

## Step 3: ✅ Host the Manifest

**Status**: COMPLETE

The manifest file is hosted at: **`public/.well-known/farcaster.json`**

**Deployment Path**: When deployed to il3muzik.app, it will be accessible at:
```
https://il3muzik.app/.well-known/farcaster.json
```

**File Location**: [public/.well-known/farcaster.json](public/.well-known/farcaster.json)

---

## Step 4: ✅ Update the Manifest

**Status**: COMPLETE

Your manifest has been updated with all required fields per the Base docs.

**Current Manifest**:
```json
{
  "accountAssociation": {
    "header": "",
    "payload": "",
    "signature": ""
  },
  "miniapp": {
    "version": "1",
    "name": "iL3-MuziK",
    "homeUrl": "https://il3muzik.app",
    "iconUrl": "https://il3muzik.app/icon-192x192.png",
    "splashImageUrl": "https://il3muzik.app/splash.png",
    "splashBackgroundColor": "#667eea",
    "webhookUrl": "https://api.il3muzik.app/webhook",
    "subtitle": "Decentralized Music with OnChain Rewards",
    "description": "Stream music and earn crypto rewards. Artists get 70% instantly on every stream.",
    "screenshotUrls": [
      "https://il3muzik.app/screenshots/screenshot1.png",
      "https://il3muzik.app/screenshots/screenshot2.png",
      "https://il3muzik.app/screenshots/screenshot3.png"
    ],
    "primaryCategory": "music",
    "tags": ["music", "streaming", "crypto", "rewards", "web3", "blockchain"],
    "heroImageUrl": "https://il3muzik.app/hero.png",
    "tagline": "Stream, Earn, Own",
    "ogTitle": "iL3-MuziK - Decentralized Music Streaming",
    "ogDescription": "Stream millions of songs with blockchain-backed rewards. Artists earn 70% per stream.",
    "ogImageUrl": "https://il3muzik.app/og-image.png",
    "noindex": false
  }
}
```

**Field Mapping** (Base docs → Your config):
- ✅ `version`: "1"
- ✅ `name`: "iL3-MuziK"
- ✅ `homeUrl`: https://il3muzik.app
- ✅ `iconUrl`: https://il3muzik.app/icon-192x192.png
- ✅ `splashImageUrl`: https://il3muzik.app/splash.png
- ✅ `splashBackgroundColor`: #667eea
- ✅ `webhookUrl`: https://api.il3muzik.app/webhook
- ✅ `subtitle`: Decentralized Music with OnChain Rewards
- ✅ `description`: Stream music and earn crypto rewards...
- ✅ `screenshotUrls`: 3 screenshots configured
- ✅ `primaryCategory`: "music"
- ✅ `tags`: music, streaming, crypto, rewards, web3, blockchain
- ✅ `heroImageUrl`: https://il3muzik.app/hero.png
- ✅ `tagline`: Stream, Earn, Own
- ✅ `ogTitle`: iL3-MuziK - Decentralized Music Streaming
- ✅ `ogDescription`: Stream millions of songs with blockchain-backed rewards...
- ✅ `ogImageUrl`: https://il3muzik.app/og-image.png
- ✅ `noindex`: false (publicly discoverable)

---

## Step 5: 🔄 Create accountAssociation Credentials

**Status**: PENDING (Requires Deployment)

Account association credentials verify ownership of your app. They must be generated after deployment.

### Prerequisites
1. All code changes are live on production
2. Manifest file is accessible at: https://il3muzik.app/.well-known/farcaster.json
3. CORS headers are properly configured

### Generation Process

1. **Deploy all changes** to production first (see Step 8 below)

2. **Navigate to the Base Build Account Association Tool**:
   ```
   https://www.base.dev/preview?tab=account
   ```

3. **Enter your domain** in the `App URL` field:
   ```
   il3muzik.app
   ```
   (Don't include https:// or www.)

4. **Click "Submit"** button

5. **Click "Verify"** button that appears

6. **Sign with your Base Account** and follow instructions

7. **Copy the generated credentials**:
   ```json
   {
     "header": "eyJmaWQiOjk...",
     "payload": "eyJkb21haW4i...",
     "signature": "MHgwMDAwMDAwM..."
   }
   ```

8. **Paste credentials** into `public/.well-known/farcaster.json`:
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

9. **Redeploy** the updated manifest

10. **Verify** credentials are working via Base Build tool

### Notes
- Signatures generated with Base Account are longer than Farcaster custody wallet signatures
- Credentials must be regenerated if domain changes
- Keep credentials secure and don't commit them to public repositories (use environment variables in production)

---

## Step 6: ✅ Add Embed Metadata

**Status**: COMPLETE

The `fc:miniapp` metadata has been added to [index.html](index.html) (lines 28-43):

```html
<!-- Base Mini App Metadata -->
<meta name="fc:miniapp" content='{
  "version":"next",
  "imageUrl":"https://il3muzik.app/embed-image.png",
  "button":{
    "title":"Launch iL3-MuziK",
    "action":{
      "type":"launch_miniapp",
      "name":"iL3-MuziK",
      "url":"https://il3muzik.app",
      "splashImageUrl":"https://il3muzik.app/splash.png",
      "splashBackgroundColor":"#667eea"
    }
  }
}' />
```

**What This Does**:
- Generates rich embeds when app is shared in Farcaster
- Creates launch button in Base app
- Shows splash screen on app launch
- Required for the Mini App to display properly

**Verification**:
1. Share https://il3muzik.app in a Farcaster post
2. Should see card with "Launch iL3-MuziK" button
3. Button should trigger app launch with splash screen

---

## Step 7: 🔄 Push to Production

**Status**: PENDING

Ensure all changes are live on the production domain.

### Deployment Checklist

**Pre-Deployment**:
- [ ] All code changes committed
- [ ] Build passes without errors: `npm run build`
- [ ] No console errors in dev: `npm run dev`
- [ ] All new dependencies resolved

**Build Production Bundle**:
```bash
# Build the UI
npm run build

# Build the Tauri application (if using desktop app)
npm run tauri build --release

# Output locations:
# - Web bundle: dist/
# - Desktop app: src-tauri/target/release/bundle/
```

**Deployment Targets**:
- [ ] Web app deployed to: `https://il3muzik.app`
- [ ] Manifest accessible at: `https://il3muzik.app/.well-known/farcaster.json`
- [ ] API endpoint ready at: `https://api.il3muzik.app`
- [ ] Assets cached with proper headers
- [ ] CORS headers configured

**Verification Commands**:
```bash
# Check manifest is accessible
curl https://il3muzik.app/.well-known/farcaster.json | jq .

# Check main page loads
curl https://il3muzik.app | grep "fc:miniapp"

# Check status codes
curl -I https://il3muzik.app
# Should return: HTTP/1.1 200 OK
```

---

## Step 8: ✅ Preview Your App

**Status**: READY (After deployment)

Use the Base Build Preview tool to validate your app.

### Preview Steps

1. **Go to Base Build Preview**:
   ```
   https://www.base.dev/preview
   ```

2. **Enter your app URL**:
   ```
   il3muzik.app
   ```

3. **Check the "Metadata" tab**:
   - [ ] `fc:miniapp` metadata present
   - [ ] `version`: "next"
   - [ ] `imageUrl`: loads correctly
   - [ ] Button title: "Launch iL3-MuziK"
   - [ ] Button action type: "launch_miniapp"
   - [ ] App name: "iL3-MuziK"
   - [ ] Splash image URL: valid
   - [ ] Background color: displays correctly

4. **Check the "Account Association" tab**:
   - [ ] Account association status displays
   - [ ] Shows "Verified" if credentials are present and correct
   - [ ] Shows "Not verified" if credentials are missing

5. **Click "Launch" button**:
   - [ ] App loads without errors
   - [ ] Console shows: `✓ iL3-MuziK Mini App ready signal sent!`
   - [ ] User context loads: `✓ iL3-MuziK initialized for FID: {number}`
   - [ ] UI renders correctly
   - [ ] Responsive design works
   - [ ] Touch interactions functional
   - [ ] Safe areas respected (notches, etc.)

6. **Test Rich Embeds**:
   - [ ] Share https://il3muzik.app in Farcaster
   - [ ] Card displays with app icon and button
   - [ ] Button says "Launch iL3-MuziK"
   - [ ] Clicking button opens app in Base

---

## Step 9: 🔄 Post to Publish

**Status**: PENDING (After account association)

Publishing makes your Mini App discoverable in the Base app.

### Publishing Process

1. **Create a post in the Base app**:
   - Open Base app
   - Create new post
   - Paste your app URL: `https://il3muzik.app`

2. **Post Content Example**:
   ```
   🎵 Introducing iL3-MuziK!

   Stream music and earn crypto rewards.
   Artists get 70% on every stream instantly.

   ✨ Features:
   • Decentralized streaming
   • OnChain rewards (1000 iL3 = $1)
   • Artist-first platform (70% artist, 20% tax, 10% platform)
   • Multi-chain support

   Launch the Mini App now →
   https://il3muzik.app

   #baseapp #miniapp #music #web3 #blockchain
   ```

3. **Publish the post**:
   - Click "Post" button
   - Wait for post to appear in feed

4. **Verify Rich Embed**:
   - [ ] Post shows app card
   - [ ] Card has "Launch iL3-MuziK" button
   - [ ] Clicking button opens app in Base
   - [ ] App maintains state and functionality

5. **Share Widely**:
   - Announce in Discord
   - Tweet from official accounts
   - Share in communities
   - Monitor for engagement

---

## Deployment Timeline

### Phase 1: Staging (Week 1)
- Deploy to staging environment (staging.il3muzik.app)
- Test in Base Build preview
- Fix any issues found
- Get team approval

### Phase 2: Production (Week 2)
- Deploy all changes to il3muzik.app
- Verify manifest accessibility
- Generate account association credentials
- Update manifest with credentials
- Final validation in Base Build

### Phase 3: Publishing (Week 2)
- Create Base app post
- Publish to social media
- Monitor metrics
- Respond to feedback

### Phase 4: Optimization (Week 3-4)
- Track user engagement metrics
- Identify and fix bugs
- Collect community feedback
- Plan v1.1 features

---

## Critical Checklist

Before publishing, ensure:

### Code Quality
- [ ] `cargo fmt --all` passes
- [ ] `cargo clippy --all` has no errors
- [ ] No console.log() calls left in production
- [ ] All error handling in place
- [ ] No private keys or secrets in frontend

### Configuration
- [ ] All image URLs are valid and public
- [ ] Splash screen image dimensions correct
- [ ] Icon image is 192x192 or similar
- [ ] OG image is 1200x630 or similar
- [ ] All URLs use HTTPS

### Deployment
- [ ] Manifest file deployed and accessible
- [ ] CORS headers configured correctly
- [ ] Cache headers optimized
- [ ] SSL certificate valid and auto-renews
- [ ] DNS records correct
- [ ] CDN configured (if using)

### Testing
- [ ] Tested in Base Build preview
- [ ] Tested on multiple devices (iPhone, Android, desktop)
- [ ] Tested landscape and portrait orientations
- [ ] Tested with different notch styles (if applicable)
- [ ] Tested with slow network (throttle in DevTools)
- [ ] Performance metrics acceptable

### Monitoring
- [ ] Error tracking configured (Sentry, etc.)
- [ ] Analytics configured (GA4, etc.)
- [ ] Uptime monitoring configured
- [ ] Error alerts configured
- [ ] Performance alerts configured

---

## Useful Links

- **Base Mini Apps Documentation**: https://docs.base.org/mini-apps
- **Farcaster Mini App SDK**: https://github.com/farcasterxyz/miniapp-sdk
- **Base Build Preview Tool**: https://www.base.dev/preview
- **Base Build Account Association**: https://www.base.dev/preview?tab=account
- **Base App**: https://base.org

---

## Next Steps

1. **Build production bundle**: `npm run build`
2. **Deploy to il3muzik.app**
3. **Verify manifest accessibility**
4. **Generate account association credentials** via Base Build
5. **Test in Base Build preview**
6. **Create and publish Base app post**
7. **Monitor metrics and user feedback**

---

**Status**: Ready for Staging Deployment  
**Last Updated**: February 17, 2026  
**Configured for Domain**: il3muzik.app

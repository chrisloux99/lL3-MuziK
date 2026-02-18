# Base Mini App Deployment Checklist

## Pre-Deployment (Week 1)

### Code Preparation
- [ ] Install @farcaster/miniapp-sdk via npm
- [ ] Create BaseAppInitializer Leptos component
- [ ] Create BaseAppManager backend module
- [ ] Add Base-specific components (FarcasterUserInfo, MiniAppActions, etc.)
- [ ] Add fc:miniapp metadata to index.html
- [ ] Create .well-known/farcaster.json manifest
- [ ] Verify all imports and dependencies

### Testing (Local)
- [ ] `npm install` completes without errors
- [ ] `npm run dev` starts without issues
- [ ] BaseAppInitializer mounts correctly
- [ ] Component state management works
- [ ] No console errors in dev mode
- [ ] Responsive design tested on mobile devices
- [ ] All buttons are clickable and functional
- [ ] Safe area insets respected on notched devices

### Code Quality
- [ ] `cargo fmt --all` passes
- [ ] `cargo clippy --all` passes with no warnings
- [ ] No unused imports or variables
- [ ] All new functions have documentation
- [ ] Error handling is comprehensive
- [ ] No console.log() calls left in production code

### Documentation
- [ ] BASE_MINIAPP_GUIDE.md complete and accurate
- [ ] All components documented
- [ ] Integration steps clearly written
- [ ] Troubleshooting section included
- [ ] Security guidelines documented

---

## Staging Deployment (Week 2)

### Infrastructure
- [ ] Staging domain configured (e.g., staging.il3muzik.app)
- [ ] SSL certificate installed
- [ ] CORS headers configured
- [ ] .well-known directory accessible
- [ ] Manifest file accessible at `https://staging.il3muzik.app/.well-known/farcaster.json`

### Staging Build
```bash
npm run build
npm run tauri build
# Outputs ready in: src-tauri/target/release/bundle/
```
- [ ] Build completes without errors
- [ ] Bundle size reasonable (< 10MB compressed)
- [ ] All assets included
- [ ] No missing dependencies

### Staging Testing
- [ ] Deploy to staging environment
- [ ] Test on actual iOS device (if available)
- [ ] Test on actual Android device (if available)
- [ ] Use Base Build preview tool: https://www.base.dev/preview
- [ ] Verify manifest loads correctly
- [ ] Test Mini App initialization
- [ ] Verify Farcaster user context loads
- [ ] Test all UI components render
- [ ] Verify responsive design on multiple devices
- [ ] Test touch interactions
- [ ] Verify keyboard navigation works
- [ ] Check performance (load time < 3s)
- [ ] Test error states
- [ ] Verify safe area handling

### Base Build Preview Validation
1. Go to https://www.base.dev/preview
2. Enter staging domain
3. Check "Metadata" tab
   - [ ] fc:miniapp metadata present
   - [ ] All required fields filled
   - [ ] Image URLs valid and loading
   - [ ] Button action configured correctly
4. Check "Account association" tab (can skip for staging)
5. Click "Launch" button
   - [ ] App loads in preview
   - [ ] No errors in console
   - [ ] UI renders correctly
   - [ ] Interactions work

### Integration Testing
- [ ] Token system works in Mini App context
- [ ] Wallet integration works with Farcaster addresses
- [ ] Streaming session tracking works
- [ ] Balance updates reflect in UI
- [ ] Artist earnings display correctly
- [ ] Share functionality (if implemented)

### Performance Testing
- [ ] Lighthouse score > 80 (Desktop)
- [ ] Lighthouse score > 75 (Mobile)
- [ ] Load time < 3 seconds on 4G
- [ ] First contentful paint < 1.5s
- [ ] Time to interactive < 3s
- [ ] No layout shifts (CLS < 0.1)

### Security Testing
- [ ] No private keys in frontend
- [ ] No sensitive data in localStorage
- [ ] API endpoints properly validated
- [ ] HTTPS enforced
- [ ] CSP headers configured
- [ ] XSS protections in place
- [ ] CSRF tokens implemented

---

## Production Deployment (Week 3)

### Production Build
```bash
npm run build --production
npm run tauri build --release
```
- [ ] Build completes successfully
- [ ] Production bundle optimized
- [ ] All minification applied
- [ ] Source maps generated (for debugging)
- [ ] Build size acceptable

### Production Infrastructure
- [ ] Production domain ready: il3muzik.app
- [ ] SSL certificate valid (auto-renew configured)
- [ ] CDN configured for static assets
- [ ] Cache headers optimized
- [ ] CORS headers properly set
- [ ] Monitoring and alerting configured
- [ ] Error tracking (Sentry/similar) setup
- [ ] Analytics configured (GA4/similar)

### Manifest File Setup
```json
{
  "accountAssociation": {
    "header": "",
    "payload": "",
    "signature": ""
  },
  "miniapp": {
    ...
  }
}
```
- [ ] Manifest file deployed at production URL
- [ ] File accessible and returning 200 status
- [ ] MIME type set to application/json
- [ ] No auth required for manifest access

### Account Association Generation
1. Ensure all production code is live
2. Go to https://www.base.dev/preview?tab=account
3. Enter production domain: `il3muzik.app`
4. Click "Submit"
5. Click "Verify" button
6. Follow instructions to sign with Base Account
- [ ] Signature generated successfully
- [ ] Copy accountAssociation fields
- [ ] Paste into production manifest
- [ ] Verify manifest updated correctly
- [ ] Test that verification still works

### Production Validation
- [ ] Go to https://www.base.dev/preview
- [ ] Enter production domain
- [ ] Verify all metadata loads correctly
- [ ] Verify account association displays as verified
- [ ] Click "Launch" to test live app

### Final Checks Before Publishing
- [ ] No error messages in console
- [ ] All images load correctly
- [ ] All buttons are functional
- [ ] Responsive design works
- [ ] Performance acceptable
- [ ] Analytics tracking enabled
- [ ] Error tracking working
- [ ] Monitoring alerts configured

---

## Publishing (Week 3 - Final)

### Create Base Post
1. Open Base app
2. Create new post with:
   - [ ] App URL: `https://il3muzik.app`
   - [ ] Compelling description
   - [ ] Call-to-action
   - [ ] Relevant hashtags (#baseapp #miniapp #music #web3)

Example Post:
```
🎵 Introducing iL3-MuziK!

Stream music and earn crypto rewards.
Artists get 70% on every stream instantly.

✨ Features:
• Decentralized streaming
• OnChain rewards
• Artist-first platform
• Multi-chain support

Launch the Mini App now →
https://il3muzik.app

#baseapp #music #web3
```

- [ ] Post created and published
- [ ] Link verification works
- [ ] Post shows rich embed with app button
- [ ] Launch button functional

### Social Media Announcement
- [ ] Tweet from @il3muzik account
- [ ] Discord announcement in #announcements
- [ ] Community email announcement
- [ ] LinkedIn post for professionals
- [ ] Medium article about launch

### Monitoring (First 24 Hours)
- [ ] Error rate < 0.1%
- [ ] Response times acceptable
- [ ] No database issues
- [ ] Wallet connections working
- [ ] Transactions processing
- [ ] No reports of bugs

### Post-Launch Support (Week 4)
- [ ] Monitor social media for feedback
- [ ] Respond to community questions
- [ ] Fix critical bugs immediately
- [ ] Document issues and resolutions
- [ ] Collect user feedback
- [ ] Plan v1.1 improvements

---

## Health Checks (Daily for First Week)

### System Status
```bash
# Check if manifest is accessible
curl https://il3muzik.app/.well-known/farcaster.json | jq .

# Check app loads
curl https://il3muzik.app | grep "fc:miniapp"

# Check API health
curl https://api.il3muzik.app/health
```

- [ ] Manifest accessible
- [ ] App loads
- [ ] API responding
- [ ] Database connected
- [ ] No critical errors in logs

### User Metrics
- [ ] Track daily active users
- [ ] Monitor transaction success rate
- [ ] Check average session length
- [ ] Track error frequency
- [ ] Monitor feature usage

---

## Rollback Plan

If critical issues occur:

1. **Immediate Actions**
   - [ ] Disable Mini App in manifest (set noindex: true)
   - [ ] Post notice in Discord
   - [ ] Tweet status update
   - [ ] Begin debugging

2. **Rollback Steps**
   ```bash
   # Revert to previous working version
   git revert <commit>
   npm run build
   npm run tauri build
   # Redeploy
   ```
   - [ ] Push hotfix
   - [ ] Verify fix on staging
   - [ ] Redeploy to production
   - [ ] Test thoroughly
   - [ ] Re-enable Mini App

3. **Communication**
   - [ ] Post incident report
   - [ ] Explain resolution
   - [ ] Provide ETA for full fix
   - [ ] Thank users for patience

---

## Post-Deployment Success Metrics

### Week 1 Goals
- [ ] 100+ active users
- [ ] 95%+ transaction success rate
- [ ] < 2s average load time
- [ ] < 0.5% error rate
- [ ] Positive user feedback

### Month 1 Goals
- [ ] 1000+ active users
- [ ] 10,000+ transactions processed
- [ ] Top 50 app on Base
- [ ] Featured in Base app gallery
- [ ] 4.5+ star rating

### Quarter 1 Goals
- [ ] 10,000+ monthly active users
- [ ] 100,000+ transactions
- [ ] $1M+ in streaming payments
- [ ] Top 10 app on Base
- [ ] Press coverage

---

## Emergency Contacts

- **Engineering Lead**: [Contact]
- **DevOps**: [Contact]
- **Product Manager**: [Contact]
- **Community Manager**: [Contact]
- **Base Support**: support@base.org
- **Discord Mods**: [Contact]

---

## Checklist Completion

- [ ] All pre-deployment items complete
- [ ] All staging deployment items complete
- [ ] All production deployment items complete
- [ ] Publishing completed successfully
- [ ] Initial monitoring period passed
- [ ] Team debriefing completed
- [ ] Post-mortem created (if needed)

**Deployment Date**: ___________  
**Deployed By**: ___________  
**Verified By**: ___________  

---

**Status**: Ready for Deployment  
**Last Updated**: February 17, 2026

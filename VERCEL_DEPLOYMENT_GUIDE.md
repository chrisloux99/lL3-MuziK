# Vercel Deployment Setup Guide

Complete guide to deploy iL3-MuziK to Vercel with staging and production environments.

---

## 🚀 Quick Start (5 minutes)

### 1. Connect GitHub to Vercel

```bash
# Go to https://vercel.com/new
# 1. Click "Continue with GitHub"
# 2. Authorize Vercel
# 3. Select your iL3-MuziK repository
# 4. Click "Import"
```

### 2. Configure Project Settings

**In Vercel Dashboard**:
1. Go to **Settings** → **Environment Variables**
2. Add all variables from `.env.staging` for staging
3. Select **Environment**: **Preview** and **Development**
4. Click **Save**

### 3. Deploy to Staging

```bash
# Push to staging branch
git checkout -b staging
git push origin staging
```

**Automatic**:
- GitHub Actions runs tests
- Deploys to `staging.il3muzik.app`
- Runs smoke tests
- Posts Discord notification

---

## 📋 Full Setup Instructions

### Step 1: Create Vercel Account

1. Go to https://vercel.com/signup
2. Sign up with GitHub
3. Authorize Vercel access to your repositories

### Step 2: Create Vercel Project

1. Click **"Add New"** → **"Project"**
2. Search for **iL3-MuziK** repository
3. Click **"Import"**
4. Set project name: `il3-muzik`
5. Set Framework: **Other** (for Leptos/Trunk)
6. Set Root Directory: `./` (or `.`)
7. Click **"Deploy"** (initial deploy will fail, that's OK)

### Step 3: Get Required Secrets

You'll need these from Vercel Dashboard:

1. **Go to Settings** → **General**
   - Copy **Project ID** → `VERCEL_PROJECT_ID`
   - Copy **Org ID** → `VERCEL_ORG_ID` (if using team)

2. **Go to Settings** → **Tokens** (Account Settings)
   - Create new token → Copy → `VERCEL_TOKEN`

3. **Go to Deployments**
   - Right-click preview link → Copy → Test staging URL

### Step 4: Configure GitHub Secrets

1. Go to your GitHub repository
2. **Settings** → **Secrets and variables** → **Actions**
3. Create these secrets:

```
VERCEL_TOKEN = (from Vercel Account Settings)
VERCEL_ORG_ID = (from Vercel Project Settings)
VERCEL_PROJECT_ID = (from Vercel Project Settings)

STAGING_FARCASTER_API_KEY = your_key_here
STAGING_INFURA_KEY = your_key_here
STAGING_IL3_TOKEN_ADDRESS = 0x...
STAGING_STREAMING_DISTRIBUTOR_ADDRESS = 0x...
STAGING_DATABASE_URL = postgresql://...
STAGING_GA4_ID = G_...
STAGING_SENTRY_DSN = https://...
STAGING_WEBHOOK_SECRET = your_secret_here
STAGING_BASE_ACCOUNT_ADDRESS = 0x...
STAGING_BASE_ACCOUNT_KEY = 0x...
STAGING_CSRF_TOKEN_SECRET = your_secret_here
STAGING_SESSION_SECRET = your_secret_here

PRODUCTION_FARCASTER_API_KEY = your_key_here
PRODUCTION_INFURA_KEY = your_key_here
PRODUCTION_IL3_TOKEN_ADDRESS = 0x...
PRODUCTION_STREAMING_DISTRIBUTOR_ADDRESS = 0x...
PRODUCTION_DATABASE_URL = postgresql://...
PRODUCTION_GA4_ID = G_...
PRODUCTION_SENTRY_DSN = https://...
PRODUCTION_WEBHOOK_SECRET = your_secret_here
PRODUCTION_BASE_ACCOUNT_ADDRESS = 0x...
PRODUCTION_BASE_ACCOUNT_KEY = 0x...
PRODUCTION_CSRF_TOKEN_SECRET = your_secret_here
PRODUCTION_SESSION_SECRET = your_secret_here

DISCORD_WEBHOOK = https://discordapp.com/api/webhooks/...
MAIL_SERVER = smtp.gmail.com
MAIL_PORT = 587
MAIL_USERNAME = your_email@gmail.com
MAIL_PASSWORD = your_app_password
```

### Step 5: Configure Vercel Environment Variables

**For Staging** (`staging.il3muzik.app`):

1. In Vercel Dashboard → **Settings** → **Environment Variables**
2. Add each variable:

```
ENVIRONMENT = staging (Environment: Preview, Development)
NEXT_PUBLIC_API_URL = https://api.staging.il3muzik.app
NEXT_PUBLIC_DOMAIN = staging.il3muzik.app
NEXT_PUBLIC_FARCASTER_API_KEY = ${STAGING_FARCASTER_API_KEY}
```

**For Production** (`il3muzik.app`):

Same process but use `production` values in production environment.

### Step 6: Set Custom Domains

**Staging Domain**:
1. Vercel Dashboard → **Settings** → **Domains**
2. Click **"Add"**
3. Enter: `staging.il3muzik.app`
4. Follow DNS setup instructions
5. Update DNS records at your registrar

**Production Domain**:
1. Click **"Add"**
2. Enter: `il3muzik.app`
3. Follow DNS setup instructions
4. Update DNS records at your registrar

### Step 7: Configure Git Branches

In Vercel Dashboard → **Settings** → **Git**:

- **Production Branch**: `main`
- **Preview Branches**: `staging`, `develop`
- **Auto-deploy**: Enabled

---

## 🔄 Deployment Workflow

### Deploy to Staging

```bash
# 1. Create feature branch
git checkout -b feature/your-feature

# 2. Make changes
# ... edit files ...

# 3. Commit and push
git add .
git commit -m "Add your feature"
git push origin feature/your-feature

# 4. Create Pull Request
# GitHub UI → Create PR to staging branch

# 5. Automated Testing
# GitHub Actions runs automatically:
# - npm run lint
# - npm run test
# - npm run build

# 6. Merge to Staging
# After tests pass, merge PR to staging

# 7. Automatic Deployment
# GitHub Actions deploys to https://staging.il3muzik.app
# Runs smoke tests
# Posts notification to Discord
```

### Deploy to Production

```bash
# 1. Test staging thoroughly
# https://staging.il3muzik.app

# 2. Merge staging to main
git checkout main
git merge staging
git push origin main

# 3. GitHub Actions runs:
# - Full test suite
# - Security audit
# - Bundle size check
# - Deploys to production

# 4. Monitor production
# Check logs, errors, metrics
```

### Rollback from Production

If critical issues occur:

```bash
# Option 1: Revert commit
git revert HEAD
git push origin main

# Option 2: Via Vercel Dashboard
# Deployments → Select previous working deployment
# → Click "..." → "Promote to Production"

# Option 3: Trigger workflow manually
# GitHub UI → Actions → "Deploy to Production"
# → "Run workflow" → Select "rollback"
```

---

## ✅ Verification Checklist

### After Staging Deploy

- [ ] Go to https://staging.il3muzik.app
- [ ] App loads without errors
- [ ] Console shows: `✓ iL3-MuziK Mini App ready signal sent!`
- [ ] Check responsive design on mobile
- [ ] Test all UI interactions
- [ ] Verify Dark/Light mode switching
- [ ] Check all images load
- [ ] Test wallet connection
- [ ] Test streaming functionality
- [ ] Verify manifest accessible: https://staging.il3muzik.app/.well-known/farcaster.json

### After Production Deploy

All staging checks PLUS:

- [ ] Generate account association credentials
- [ ] Update manifest with credentials
- [ ] Test in Base Build Preview: https://www.base.dev/preview
- [ ] Create test post in Base with link
- [ ] Verify rich embed displays correctly
- [ ] Verify launch button works
- [ ] Check analytics tracking
- [ ] Monitor error rates (< 0.1%)
- [ ] Monitor API response times (< 200ms)
- [ ] Verify database health

---

## 📊 Monitoring & Logs

### View Deployment Logs

**Option 1: Vercel Dashboard**
1. Click **"Deployments"**
2. Select deployment
3. Click **"Logs"** tab

**Option 2: GitHub Actions**
1. Go to repository
2. Click **"Actions"**
3. Select workflow run
4. Click **"Deploy to Staging/Production"** job
5. Expand steps to see logs

### Enable Error Tracking

**Sentry Setup**:
```bash
npm install @sentry/browser @sentry/tracing
```

See: [Sentry Integration Guide](./SENTRY_SETUP.md)

### Enable Analytics

**Google Analytics 4 Setup**:
```bash
npm install gtag
```

See: [Analytics Setup Guide](./ANALYTICS_SETUP.md)

---

## 🔐 Security Best Practices

### Environment Variables

- ✅ Store secrets in GitHub Secrets
- ✅ Never commit `.env` files
- ✅ Use different keys for staging/production
- ✅ Rotate keys regularly
- ✅ Use environment-specific secrets

### Deployment Security

- ✅ Enable 2FA on Vercel account
- ✅ Enable 2FA on GitHub account
- ✅ Limit branch protection to `main` branch
- ✅ Require PR reviews before merge
- ✅ Require status checks pass before merge

### CORS & CSP

Configured in `vercel.json`:
- ✅ CORS headers for `.well-known/farcaster.json`
- ✅ Content-Security-Policy headers
- ✅ X-Frame-Options: SAMEORIGIN
- ✅ X-Content-Type-Options: nosniff

---

## 🚨 Troubleshooting

### Build Fails

**Check logs**:
```bash
# View recent deployment logs
vercel logs --follow
```

**Common issues**:
- Missing dependencies: `npm install`
- Build errors: `npm run build` locally to debug
- Environment variables: Check all are set

### Deployment Takes Too Long

- Monitor at: https://vercel.com/docs/monitoring
- Check function execution time
- Optimize build process

### Domain Not Working

1. Check DNS records updated:
   - `dig staging.il3muzik.app`
   - Should show Vercel nameservers

2. Wait for DNS propagation (up to 24 hours)

3. Force refresh DNS:
   ```bash
   # macOS
   sudo dscacheutil -flushcache
   
   # Windows (PowerShell)
   ipconfig /flushdns
   ```

### Environment Variables Not Loading

1. Ensure variables added to Vercel dashboard
2. Ensure correct environment selected (Preview/Production)
3. Redeploy: Clear cache and redeploy
4. Check variable names match exactly (case-sensitive)

---

## 📈 Performance Optimization

### Reduce Build Time

- Use `--release` flag for optimized builds
- Cache npm dependencies
- Parallel testing with GitHub Actions

### Reduce App Size

- Enable minification in `vercel.json`
- Use tree-shaking for unused dependencies
- Optimize WASM bundle size

### Monitor Performance

**Vercel Analytics**:
- Dashboard → **Analytics** tab
- Track Core Web Vitals
- Monitor edge function duration

---

## 🆘 Support & Resources

### Documentation
- [Vercel Documentation](https://vercel.com/docs)
- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [Base Mini Apps Docs](https://docs.base.org/mini-apps)

### Contact
- **Vercel Support**: support@vercel.com
- **GitHub Support**: support@github.com
- **Base Support**: support@base.org

---

## Next Steps

1. ✅ Set up Vercel project
2. ✅ Configure GitHub secrets
3. ✅ Deploy to staging
4. 🔄 Generate account association credentials
5. 🔄 Deploy to production
6. 🔄 Publish on Base

---

**Status**: Staging Deployment Ready  
**Last Updated**: February 17, 2026  
**Deployment Platform**: Vercel

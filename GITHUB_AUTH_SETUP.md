# GitHub Authentication Setup Guide

## Problem
You're getting: `Permission denied to chrisloux99`

This means the SSH key or GitHub credentials aren't configured correctly.

---

## Solution: Use Personal Access Token (PAT)

### Option 1: GitHub CLI (Easiest - Recommended)

```bash
# 1. Install GitHub CLI
# Download from: https://cli.github.com/

# 2. Authenticate
gh auth login

# 3. Select options:
#    - What account do you want to log into? → GitHub.com
#    - What is your preferred protocol? → HTTPS
#    - Authenticate with your GitHub credentials? → Paste your token or login

# 4. Try push again
git push -u origin staging
```

### Option 2: Git Credential Manager

```bash
# On Windows, Git should prompt for credentials automatically
# 1. Run: git push -u origin staging
# 2. Browser window opens → Sign in to GitHub
# 3. Authorization completes
# 4. Push continues automatically
```

### Option 3: Personal Access Token (Manual)

```bash
# 1. Go to: https://github.com/settings/tokens
# 2. Click "Generate new token" → "Generate new token (classic)"
# 3. Name: "iL3-MuziK Deployment"
# 4. Select scopes:
#    ✅ repo (all)
#    ✅ workflow
#    ✅ read:org
# 5. Click "Generate token"
# 6. Copy token

# 7. In PowerShell, replace <TOKEN> and run:
$token = "<YOUR_TOKEN_HERE>"
$repo = "https://$($token)@github.com/Moosync/Moosync.git"
git remote set-url origin $repo

# 8. Now push
git push -u origin staging
```

### Option 4: SSH Key (More Secure)

```bash
# 1. Generate SSH key (if not already done)
ssh-keygen -t ed25519 -C "your_email@example.com"

# 2. Add to ssh-agent
eval "$(ssh-agent -s)"
ssh-add ~/.ssh/id_ed25519

# 3. Add public key to GitHub
# Go to: https://github.com/settings/keys
# Click "New SSH key"
# Paste contents of ~/.ssh/id_ed25519.pub

# 4. Change git remote to SSH
git remote set-url origin git@github.com:Moosync/Moosync.git

# 5. Test connection
ssh -T git@github.com

# 6. Now push
git push -u origin staging
```

---

## Quick Fix (Windows)

### Using Git Credential Manager

```powershell
# 1. Open PowerShell as Administrator
# 2. Try push - should prompt for login
git push -u origin staging

# 3. A dialog box will appear - sign in with your GitHub account
# 4. If prompted, allow access
```

---

## Which Method to Use?

| Method | Ease | Security | Recommended For |
|--------|------|----------|-----------------|
| GitHub CLI | Easy | Good | Everyone |
| Credential Manager | Very Easy | Good | Windows users |
| PAT | Medium | Good | CI/CD systems |
| SSH | Hard | Best | Advanced users |

**Recommendation**: Use GitHub CLI or Windows Credential Manager

---

## Push Command (After Auth)

Once authenticated, simply run:

```bash
cd 'c:\Users\jonah\Desktop\openS\Moosync'
git push -u origin staging
```

This will:
1. Push all commits to `staging` branch
2. Set up tracking with `origin/staging`
3. Trigger GitHub Actions automatically
4. Deploy to `staging.il3muzik.app`

---

## Verify Deployment

After push, check:

1. **GitHub**
   - Repository → Branches → should see `staging` branch

2. **GitHub Actions**
   - Repository → Actions
   - Should see "Deploy to Staging" workflow running
   - Watch logs in real-time

3. **Vercel** (after 2-3 minutes)
   - https://vercel.com/dashboard
   - New deployment should appear
   - Check status: "Deployment successful"

4. **Staging Site** (after deployment completes)
   - https://staging.il3muzik.app
   - Should load the app
   - Check console for: `✓ iL3-MuziK Mini App ready signal sent!`

---

## Still Having Issues?

1. **Verify you have push access**
   - Are you a collaborator on the Moosync repo?
   - Check: https://github.com/Moosync/Moosync/settings/access

2. **Check current user**
   ```bash
   git config user.email
   git config user.name
   ```

3. **Reset remote if needed**
   ```bash
   git remote remove origin
   git remote add origin https://github.com/Moosync/Moosync.git
   ```

4. **Contact repo admin** if permission denied persists

---

## After Successful Push

Once deployed to staging:

1. ✅ Test at https://staging.il3muzik.app
2. ✅ Check responsive design
3. ✅ Test all features
4. ✅ Verify manifest: https://staging.il3muzik.app/.well-known/farcaster.json
5. ✅ Then generate account association credentials
6. ✅ Finally push to `main` for production


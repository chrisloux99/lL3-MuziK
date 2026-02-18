# Add Rust to PowerShell Profile (Permanent Fix)

## Option 1: Automatic (Recommended)

Run this in PowerShell:

```powershell
# Open PowerShell profile in editor
notepad $PROFILE

# Add this line at the end:
$env:PATH += ";$env:USERPROFILE\.cargo\bin"

# Save and close
# Restart PowerShell
```

## Option 2: Manual

1. Open Notepad
2. Go to: `C:\Users\<YourUsername>\Documents\PowerShell\profile.ps1`
3. Add this line:
   ```
   $env:PATH += ";$env:USERPROFILE\.cargo\bin"
   ```
4. Save and close
5. Restart PowerShell

## Option 3: Windows Environment Variables (System-wide)

1. Press `Win + X` → System
2. Go to **Advanced system settings**
3. Click **Environment Variables**
4. Click **New** (under User variables)
5. Variable name: `CARGO_HOME`
6. Variable value: `C:\Users\<YourUsername>\.cargo\bin`
7. Click OK
8. Restart PowerShell

## Verify It Works

```powershell
# After saving and restarting PowerShell:
rustc --version
cargo --version
trunk --version
```

Should all show versions without errors.

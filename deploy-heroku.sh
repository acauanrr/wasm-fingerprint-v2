#!/bin/bash

# Deploy script for Heroku
# This script commits all changes and deploys to Heroku

set -e  # Exit on error

echo "============================================"
echo "🚀 Heroku Deployment Script"
echo "============================================"
echo ""

# Check if we're in the right directory
if [ ! -f "package.json" ]; then
    echo "❌ Error: package.json not found. Are you in the project root?"
    exit 1
fi

# Check if heroku remote exists
if ! git remote | grep -q "heroku"; then
    echo "❌ Error: Heroku remote not configured."
    echo "Run: heroku git:remote -a wasm-fingerprint-v2"
    exit 1
fi

echo "📋 Step 1: Checking git status..."
git status --short
echo ""

echo "📦 Step 2: Adding all changes to git..."
git add .
echo "✅ Files added"
echo ""

echo "💾 Step 3: Committing changes..."
read -p "Enter commit message (or press Enter for default): " COMMIT_MSG
if [ -z "$COMMIT_MSG" ]; then
    COMMIT_MSG="Deploy: Production ready with WASM files and admin panel"
fi

git commit -m "$COMMIT_MSG" || echo "⚠️  No changes to commit"
echo ""

echo "🔍 Step 4: Verifying WASM files are in git..."
if git ls-files | grep -q "public/pkg/wasm_fingerprint_bg.wasm"; then
    echo "✅ WASM files are tracked by git"
else
    echo "⚠️  WARNING: WASM files might not be committed!"
    echo "Adding WASM files forcefully..."
    git add -f public/pkg/*.wasm public/pkg/*.js public/pkg/*.d.ts public/pkg/package.json
    git commit -m "Add WASM files for Heroku deployment"
fi
echo ""

echo "🚀 Step 5: Deploying to Heroku..."
echo "This may take a few minutes..."
git push heroku main
echo ""

echo "✅ Deployment complete!"
echo ""

echo "============================================"
echo "🔗 Your application URLs:"
echo "============================================"
echo "Homepage:   https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/"
echo "Admin:      https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/admin/login"
echo "Dashboard:  https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/admin/dashboard"
echo "API Stats:  https://wasm-fingerprint-v2-d1fe808e8409.herokuapp.com/api/stats"
echo ""

echo "============================================"
echo "📊 Next steps:"
echo "============================================"
echo "1. View logs:        heroku logs --tail"
echo "2. Open app:         heroku open"
echo "3. Check config:     heroku config"
echo "4. Set admin creds:  heroku config:set ADMIN_PASSWORD=YourSecurePassword"
echo ""

read -p "Would you like to view the logs now? (y/n) " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    heroku logs --tail
fi

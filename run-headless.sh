#!/usr/bin/env bash

echo "🚀 Prompt Improver - Headless Mode"
echo "==================================="
echo ""
echo "This runs in the background with no GUI."
echo "Just copy text and press Ctrl+Shift+I to improve it!"
echo ""

cd /home/jordan/GitJuhb/GitJuhb/prompt-improver

# Load environment
if [ -f .env ]; then
    export $(grep -v '^#' .env | xargs)
    echo "✅ API Key loaded"
else
    echo "❌ No .env file found. Please create one with your ANTHROPIC_API_KEY"
    exit 1
fi

echo "📦 Building headless daemon..."
nix develop -c cargo build --release --bin prompt-improver-headless

echo ""
echo "🎯 Starting headless daemon..."
echo ""

exec nix develop -c ./target/release/prompt-improver-headless
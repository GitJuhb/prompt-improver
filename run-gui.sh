#!/usr/bin/env bash

# Simple GUI runner for Prompt Improver

echo "🚀 Prompt Improver - GUI Version"
echo "================================="
echo ""

cd /home/jordan/GitJuhb/GitJuhb/prompt-improver

# Load environment variables
if [ -f .env ]; then
    export $(grep -v '^#' .env | xargs)
    echo "✅ API Key loaded"
else
    echo "❌ No .env file found. Please create one with your ANTHROPIC_API_KEY"
    exit 1
fi

echo "📦 Building application..."
nix develop -c cargo build --release --bin prompt-improver-simple

echo ""
echo "🖥️  Starting GUI..."
echo "Tips:"
echo "  • Paste or type your prompt on the left"
echo "  • Click 'Improve Prompt' to enhance it"
echo "  • Copy the improved version on the right"
echo ""

exec nix develop -c ./target/release/prompt-improver-simple
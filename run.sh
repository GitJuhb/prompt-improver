#!/usr/bin/env bash

echo "🤖 Prompt Improver"
echo "=================="
echo ""
echo "📋 Copy any text and add ;;; to improve it"
echo "✨ Using Claude Sonnet 4"
echo ""

cd /home/jordan/GitJuhb/GitJuhb/prompt-improver

# Load API key
if [ -f .env ]; then
    export $(grep -v '^#' .env | xargs)
    echo "✅ API Key loaded"
else
    echo "❌ No .env file found"
    echo "Create one with: echo 'ANTHROPIC_API_KEY=your-key' > .env"
    exit 1
fi

echo "🚀 Starting..."
echo ""

exec nix develop -c cargo run --release
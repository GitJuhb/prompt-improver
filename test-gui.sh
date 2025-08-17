#!/usr/bin/env bash

echo "🧪 Testing Prompt Improver GUI..."
echo ""

cd /home/jordan/GitJuhb/GitJuhb/prompt-improver

# Load environment
export $(grep -v '^#' .env | xargs)

# Run the GUI
echo "Starting GUI application..."
echo "The window should open now. You can:"
echo "  1. Type or paste text on the left"
echo "  2. Click 'Improve Prompt' button"
echo "  3. See the improved version on the right"
echo ""

exec nix develop -c ./target/debug/prompt-improver-simple
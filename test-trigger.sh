#!/usr/bin/env bash

echo "🧪 Testing Clipboard Trigger Mode"
echo "================================="
echo ""
echo "This mode doesn't need hotkeys!"
echo "Just add ';;;' to the end of any text to improve it."
echo ""
echo "Example: Copy this text -> 'I want to learn coding;;;'"
echo ""

cd /home/jordan/GitJuhb/GitJuhb/prompt-improver

# Load environment
export $(grep -v '^#' .env | xargs)

echo "Starting clipboard monitor..."
echo "Try copying text ending with ;;;"
echo "Press Ctrl+C to exit"
echo ""

# Run the trigger daemon
exec nix develop -c cargo run --bin prompt-improver-trigger
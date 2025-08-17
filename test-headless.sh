#!/usr/bin/env bash

echo "🧪 Testing Headless Prompt Improver"
echo "===================================="
echo ""
echo "This will test the clipboard improvement without GUI"
echo ""

cd /home/jordan/GitJuhb/GitJuhb/prompt-improver

# Load environment
export $(grep -v '^#' .env | xargs)

# Test text
TEST_TEXT="I want to learn programing and make cool aps"

echo "1️⃣  Copying test text to clipboard:"
echo "   '$TEST_TEXT'"
echo ""

# Use Python to set clipboard (more reliable than xclip)
python3 << PYTHON
import subprocess
text = "$TEST_TEXT"
p = subprocess.Popen(['wl-copy'], stdin=subprocess.PIPE)
p.communicate(input=text.encode())
print("✅ Text copied to clipboard")
PYTHON

echo ""
echo "2️⃣  Starting headless daemon..."
echo "   Press Ctrl+Shift+I to improve the clipboard text"
echo "   Press Ctrl+C to exit"
echo ""

# Run the headless daemon
exec nix develop -c cargo run --bin prompt-improver-headless
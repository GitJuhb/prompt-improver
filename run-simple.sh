#!/usr/bin/env bash

# Simple runner that works without system tray

cd /home/jordan/GitJuhb/GitJuhb/prompt-improver

# Export API key from .env
export $(grep -v '^#' .env | xargs)

# Create a simple test
cat > test.txt << 'EOF'
This is a test prompt that needs improvement. I want to make a app that help me write better
EOF

echo "🚀 Prompt Improver - Simple CLI Version"
echo "========================================="
echo ""
echo "API Key loaded: ${ANTHROPIC_API_KEY:0:20}..."
echo ""
echo "Original text:"
cat test.txt
echo ""
echo "Sending to Claude for improvement..."
echo ""

# Quick Python script to test the API
python3 << 'PYTHON'
import os
import json
import requests

api_key = os.environ.get('ANTHROPIC_API_KEY')
if not api_key:
    print("Error: No API key found")
    exit(1)

headers = {
    "x-api-key": api_key,
    "anthropic-version": "2023-06-01",
    "content-type": "application/json"
}

data = {
    "model": "claude-sonnet-4-20250514",
    "max_tokens": 1000,
    "temperature": 0.3,
    "system": "You are a prompt improvement assistant. Rewrite the user's prompt to be clearer, more specific, and more effective. Return only the improved prompt.",
    "messages": [
        {
            "role": "user",
            "content": open("test.txt").read()
        }
    ]
}

response = requests.post(
    "https://api.anthropic.com/v1/messages",
    headers=headers,
    json=data
)

if response.status_code == 200:
    result = response.json()
    print("Improved prompt:")
    print("-" * 40)
    print(result['content'][0]['text'])
else:
    print(f"Error: {response.status_code}")
    print(response.text)
PYTHON
#!/usr/bin/env bash

# Load API key
export $(grep -v '^#' .env | xargs)

# Test prompt
PROMPT="I want to make a app that help me write better prompts for AI"

echo "Testing Claude API..."
echo "Original: $PROMPT"
echo ""

# Call Claude API
RESPONSE=$(curl -s https://api.anthropic.com/v1/messages \
  -H "x-api-key: $ANTHROPIC_API_KEY" \
  -H "anthropic-version: 2023-06-01" \
  -H "content-type: application/json" \
  -d '{
    "model": "claude-sonnet-4-20250514",
    "max_tokens": 1000,
    "temperature": 0.3,
    "system": "You are a prompt improvement assistant. Rewrite the users prompt to be clearer, more specific, and more effective. Return only the improved prompt without any explanation.",
    "messages": [
      {
        "role": "user",
        "content": "'"$PROMPT"'"
      }
    ]
  }')

# Extract the improved text using jq or basic parsing
echo "API Response:"
echo "$RESPONSE" | python3 -c "import sys, json; print(json.load(sys.stdin)['content'][0]['text'])" 2>/dev/null || echo "$RESPONSE"
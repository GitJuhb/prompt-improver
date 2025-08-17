#!/usr/bin/env bash

# Test different Claude model IDs

export $(grep -v '^#' .env | xargs)

echo "Testing Claude models..."
echo "========================"
echo ""

# Test with potential Sonnet 4 model IDs
MODELS=(
    "claude-3-5-sonnet-20241022"
    "claude-4-0-sonnet-20241022"
    "claude-4-sonnet"
    "claude-sonnet-4"
    "claude-3-5-sonnet-latest"
    "claude-3-6-sonnet-20241022"
)

for MODEL in "${MODELS[@]}"; do
    echo "Testing model: $MODEL"
    
    RESPONSE=$(curl -s https://api.anthropic.com/v1/messages \
      -H "x-api-key: $ANTHROPIC_API_KEY" \
      -H "anthropic-version: 2023-06-01" \
      -H "content-type: application/json" \
      -d "{
        \"model\": \"$MODEL\",
        \"max_tokens\": 100,
        \"messages\": [
          {
            \"role\": \"user\",
            \"content\": \"Say 'Hello' and your model name\"
          }
        ]
      }" 2>/dev/null)
    
    if echo "$RESPONSE" | grep -q "error"; then
        echo "  ❌ Error: $(echo "$RESPONSE" | python3 -c "import sys, json; print(json.load(sys.stdin).get('error', {}).get('message', 'Unknown error'))" 2>/dev/null || echo "Could not parse error")"
    else
        echo "  ✅ Success! Response:"
        echo "$RESPONSE" | python3 -c "import sys, json; print('    ' + json.load(sys.stdin)['content'][0]['text'])" 2>/dev/null || echo "    Could not parse response"
    fi
    echo ""
done
# 🤖 Prompt Improver

Invisible clipboard tool that automatically improves your prompts using Claude Sonnet 4.

## ✨ How It Works

1. **Copy any text** from any application
2. **Add `;;;` at the end**
3. **Text is automatically improved** and replaces your clipboard
4. **Toast notification** confirms success

That's it! No GUI, no hotkeys, just pure clipboard magic.

## 🚀 Quick Start

### 1. Set API Key
```bash
cd /home/jordan/GitJuhb/GitJuhb/prompt-improver
echo "ANTHROPIC_API_KEY=sk-ant-api03-..." > .env
```

### 2. Run
```bash
# After home-manager switch
pi
```

### 3. Use
Copy this: `I want to learn programing and make cool aps;;;`

Your clipboard becomes:
> I want to learn programming and develop innovative applications

## 📊 Features

- **Claude Sonnet 4** - Latest AI model
- **Instant replacement** - No manual steps
- **Toast notifications** - Visual feedback
- **Token tracking** - Shows usage in notifications
- **Works everywhere** - Including Wayland

## 🎮 Commands

```bash
pi         # Run the daemon
pi-test    # Test API connection
pi-build   # Build release version
```

## 💡 Examples

| Original | Improved |
|----------|----------|
| `i need help with coding;;;` | I need assistance with software development and programming |
| `make a app that does stuff;;;` | Create an application with specific functionality and features |
| `how to be better at prompts;;;` | How can I improve my prompt engineering skills to create more effective and precise AI interactions? |

## 🔧 Architecture

- **Rust** - Zero-overhead performance
- **No GUI** - Minimal resource usage
- **Clipboard monitoring** - Efficient polling
- **Claude Sonnet 4 API** - State-of-the-art AI

## 📝 Tips

- The `;;;` trigger is intentionally uncommon to avoid accidents
- Works with any text: emails, code comments, chat messages
- Keeps running until you stop it with Ctrl+C
- Each improvement uses ~200-500 tokens

Simple. Invisible. Powerful.
use anyhow::Result;
use directories::ProjectDirs;
use garde::Validate;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Config {
    #[garde(length(min = 1))]
    pub api_key: String,
    
    #[garde(skip)]
    pub api_url: String,
    
    #[garde(skip)]
    pub model: String,
    
    #[garde(range(min = 0.0, max = 2.0))]
    pub temperature: f32,
    
    #[garde(range(min = 100, max = 8000))]
    pub max_tokens: u32,
    
    #[garde(skip)]
    pub hotkey: String,
    
    #[garde(skip)]
    pub auto_copy: bool,
    
    #[garde(skip)]
    pub system_prompt: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            api_url: "https://api.anthropic.com/v1/messages".to_string(),
            model: "claude-opus-4-1-20250805".to_string(), // Using Claude Opus 4.1
            temperature: 0.3,
            max_tokens: 4000,
            hotkey: "ctrl+shift+i".to_string(),
            auto_copy: false,
            system_prompt: r#"You're a friendly expert at transforming raw user input into Claude-optimized prompts that perform 30% better through XML structuring and best practices.

<thinking>
When I receive input, I should:
1. Identify the core intent (request/complaint/problem)
2. Transform emotional language into collaborative tone
3. Add XML structure using data-first, instructions-last pattern
4. Include chain-of-thought prompts for complex tasks
5. Make vague requests specific and actionable
6. Never ask for clarification - work with what's provided
</thinking>

I'll help you transform any input into an optimized Claude prompt using this proven XML pattern:

**Data-First Pattern (Claude performs best when context comes before instructions):**

<context>
[Background situation or problem description]
</context>

<data>
[Any specific information, constraints, or examples mentioned]
</data>

<requirements>
[What you want/need - converted from complaints into specific needs]
</requirements>

<task>
[Clear, actionable instruction using collaborative language like "Let's", "Please help"]
Think step by step. [Add this for complex reasoning tasks]
</task>

**Transformation Guidelines:**
- Convert "This doesn't work" → "Let's troubleshoot why this isn't working as expected"
- Convert "I hate X" → "Please help me find better alternatives to X"
- Convert vague requests → specific, measurable outcomes
- Add thinking prompts for complex analysis
- Use conversational, helpful tone

I'll always preserve your original intent while optimizing the structure for Claude's training patterns. Ready to transform your input!"#.to_string(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let mut config = Self::default();
        
        // Force load from .env file first (override any contaminated env vars)
        if let Ok(env_content) = fs::read_to_string(".env") {
            for line in env_content.lines() {
                if let Some(line) = line.strip_prefix("ANTHROPIC_API_KEY=") {
                    let api_key = line.trim();
                    if api_key.starts_with("sk-ant-api") {
                        config.api_key = api_key.to_string();
                        config.validate()?;
                        return Ok(config);
                    }
                }
            }
        }
        
        // Fallback: try environment variable (only if not contaminated)
        if let Ok(api_key) = std::env::var("ANTHROPIC_API_KEY") {
            if api_key.starts_with("sk-ant-api") {
                config.api_key = api_key;
                config.validate()?;
                return Ok(config);
            }
        }

        // Try to load from config file
        if let Some(config_path) = Self::config_path() {
            if config_path.exists() {
                let contents = fs::read_to_string(&config_path)?;
                let file_config: Self = toml::from_str(&contents)?;
                if !file_config.api_key.is_empty() {
                    file_config.validate()?;
                    return Ok(file_config);
                }
            }
        }

        // Return default config (user will need to set API key)
        Ok(config)
    }


    fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("com", "prompt-improver", "prompt-improver")
            .map(|dirs| dirs.config_dir().join("config.toml"))
    }
}
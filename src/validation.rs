// Validation utilities - currently unused but kept for future extension
use garde::Validate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ApiKeyInput {
    #[garde(length(min = 1), pattern("^sk-ant-.*"))]
    pub api_key: String,
}
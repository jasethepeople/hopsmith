// ai_integration/models/mod.rs

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModelType {
    GPT3,
    GPT4,
    BERT,
    Custom(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub model_type: ModelType,
    pub name: String,
    pub version: String,
    pub description: String,
}

impl Model {
    pub fn get_model(model_type: ModelType) -> Option<Self> {
        match model_type {
            ModelType::GPT3 => Some(Model {
                model_type: ModelType::GPT3,
                name: "GPT-3".to_string(),
                version: "003".to_string(),
                description: "OpenAI's GPT-3 model".to_string(),
            }),
            ModelType::GPT4 => Some(Model {
                model_type: ModelType::GPT4,
                name: "GPT-4".to_string(),
                version: "004".to_string(),
                description: "OpenAI's GPT-4 model".to_string(),
            }),
            ModelType::BERT => Some(Model {
                model_type: ModelType::BERT,
                name: "BERT".to_string(),
                version: "1.0".to_string(),
                description: "BERT model".to_string(),
            }),
            ModelType::Custom(ref name) => Some(Model {
                model_type: ModelType::Custom(name.clone()),
                name: name.clone(),
                version: "1.0".to_string(),
                description: "Custom model".to_string(),
            }),
        }
    }
}

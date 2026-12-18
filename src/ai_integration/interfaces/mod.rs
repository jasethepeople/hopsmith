// ai_integration/interfaces/mod.rs

use super::models::Model;

pub struct ModelExecutionResult {
    pub output: String,
}

pub trait ModelProviderInterface {
    fn execute(&self, model: &Model, input_data: &str) -> Result<ModelExecutionResult, String>;
}

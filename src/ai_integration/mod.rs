// ai_integration/mod.rs

pub mod models;
pub mod providers;
pub mod interfaces;

pub use models::{Model, ModelType};
pub use providers::{Provider, ProviderType};
pub use interfaces::{ModelProviderInterface, ModelExecutionResult};

/// Connects to a specified model provider and executes a model.
///
/// # Arguments
///
/// * `provider` - A reference to the model provider to use.
/// * `model` - A reference to the model to execute.
/// * `input_data` - The data to input into the model.
///
/// # Returns
///
/// * A `ModelExecutionResult` containing the output of the model or an error.
///
/// # Errors
///
/// This function will return an error if the provider or model is not supported,
/// or if there is an issue during model execution.
///
/// # Examples
///
/// ```text
/// let provider = providers::get_provider(ProviderType::OpenAI).unwrap();
/// let model = models::get_model(ModelType::GPT3).unwrap();
/// let input_data = "Hello, world!";
///
/// match execute_model(&provider, &model, input_data) {
///     Ok(result) => println!("Model output: {}", result.output),
///     Err(e) => eprintln!("Model execution failed: {}", e),
/// }
/// ```
pub fn execute_model(provider: &Provider, model: &Model, input_data: &str) -> Result<ModelExecutionResult, String> {
    provider.execute(model, input_data)
}

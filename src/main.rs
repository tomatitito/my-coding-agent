use coding_agent::Agent;
use dotenvy::dotenv;
use genai::chat::Tool;
use genai::Client;
use serde_json::json;
use std::env;

#[tokio::main]
async fn main() {
    dotenv().ok();

    // Verify GROQ_API_KEY is set
    env::var("GROQ_API_KEY").expect("GROQ_API_KEY must be set");

    let client = Client::default();

    // Define tools
    let read_file_tool = Tool::new("read_file")
        .with_description("Reads a file from the local filesystem")
        .with_schema(json!({
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "The path to the file to read"
                }
            },
            "required": ["path"]
        }));

    let tools = vec![read_file_tool];

    let agent = Agent::new(client, tools);
    agent.run().await;
}

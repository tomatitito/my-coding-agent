use anthropic_sdk::{Anthropic, Tool, types::ToolInputSchema};
use coding_agent::Agent;
use dotenvy::dotenv;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{env, fs};

#[tokio::main]
async fn main() {
    dotenv().ok();
    let anthropic_api_key = env::var("ANTHROPIC_API_KEY").expect("ANTHROPIC_API_KEY: ");
    let mut tools: Vec<Tool> = vec![];

    let mut properties = serde_json::Map::new();
    properties.insert(
        "path".to_string(),
        json!({
            "type": "string",
            "description": "The path to the file to read"
        }),
    );

    let input_schema = ToolInputSchema {
        schema_type: "object".to_string(),
        properties,
        required: vec!["path".to_string()],
        additional: serde_json::Map::new(),
    };

    let read_file_tool = Tool {
        name: "read_file".to_string(),
        description: "Reads a file from the local filesystem".to_string(),
        input_schema,
    };

    eprintln!("[DEBUG] Tool schema: {:#?}", read_file_tool);
    tools.push(read_file_tool);

    if let Ok(client) = Anthropic::new(anthropic_api_key) {
        let agent = Agent::new(client, tools);
        agent.run().await;
    };
    println!("Never actually get here");
}

#[derive(Serialize, Deserialize, Debug)]
struct ReadFileInput {
    path: String,
}

fn read_file(path: &str) -> Result<String, std::io::Error> {
    // takes raw Json
    // converts into ReadFileInput
    let parsed: ReadFileInput =
        serde_json::from_str(path).expect("Parsing into ReadFileInput failed");
    // use os read file to read the file which is specified in ReadFileInput struct
    return fs::read_to_string(parsed.path);
}

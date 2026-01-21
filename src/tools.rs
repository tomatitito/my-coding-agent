use genai::chat::Tool;
use serde_json::{Value, json};
use std::fs;

pub trait AgentTool {
    fn definition(&self) -> Tool;
    fn execute(&self, input: &Value) -> String;
}

pub struct ReadFileTool;

impl AgentTool for ReadFileTool {
    fn definition(&self) -> Tool {
        Tool::new("read_file")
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
            }))
    }

    fn execute(&self, input: &Value) -> String {
        if let Some(path) = input.get("path").and_then(|p| p.as_str()) {
            match fs::read_to_string(path) {
                Ok(contents) => contents,
                Err(e) => format!("Error reading file: {}", e),
            }
        } else {
            "Error: 'path' parameter is required".to_string()
        }
    }
}

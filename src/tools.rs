use genai::chat::Tool;
use serde_json::json;

pub fn read_file_tool() -> Tool {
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

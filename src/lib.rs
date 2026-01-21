use genai::Client;
use genai::chat::{ChatMessage, ChatRequest, Tool, ToolResponse};
use serde_json::Value;
use std::{
    fs,
    io::{self, Error, Write},
};

pub struct Agent {
    client: Client,
    tools: Vec<Tool>,
}

impl Agent {
    pub fn new(client: Client, tools: Vec<Tool>) -> Self {
        Agent { client, tools }
    }

    pub async fn run(&self) {
        println!("Chat with Groq (use ctrl-c to exit)");

        loop {
            print!("\x1b[94mYou\x1b[0m: ");
            io::stdout().flush().unwrap_or(());

            let Ok(user_input) = get_user_message() else {
                eprintln!("Oops, something went wrong!");
                return;
            };

            let mut chat_req = ChatRequest::new(vec![ChatMessage::user(user_input.trim())])
                .with_tools(self.tools.clone());

            loop {
                eprintln!("[DEBUG] Sending request to Groq...");

                match self
                    .client
                    .exec_chat("llama-3.3-70b-versatile", chat_req.clone(), None)
                    .await
                {
                    Ok(chat_res) => {
                        eprintln!("[DEBUG] Got response from Groq");

                        // Display text content if present
                        if let Some(content) = chat_res.content_text_as_str() {
                            if !content.is_empty() {
                                println!("\x1b[92mGroq\x1b[0m: {}", content);
                                io::stdout().flush().unwrap_or(());
                            }
                        }

                        let tool_calls = chat_res.into_tool_calls();

                        if let Some(tool_calls) = tool_calls {
                            if !tool_calls.is_empty() {
                                let mut tool_responses = Vec::new();

                                for tool_call in &tool_calls {
                                    println!("\x1b[93m[Using tool: {}]\x1b[0m", tool_call.fn_name);

                                    let result = self
                                        .execute_tool(&tool_call.fn_name, &tool_call.fn_arguments);

                                    tool_responses
                                        .push(ToolResponse::new(tool_call.call_id.clone(), result));
                                }

                                // Add tool calls and all responses to the conversation
                                chat_req = chat_req.append_message(tool_calls);
                                for tool_response in tool_responses {
                                    chat_req = chat_req.append_message(tool_response);
                                }

                                continue;
                            }
                        }
                        break;
                    }
                    Err(e) => {
                        eprintln!("[ERROR] API call failed: {:?}", e);
                        break;
                    }
                }
            }
        }
    }

    fn execute_tool(&self, tool_name: &str, input: &Value) -> String {
        match tool_name {
            "read_file" => {
                if let Some(path) = input.get("path").and_then(|p| p.as_str()) {
                    match fs::read_to_string(path) {
                        Ok(contents) => contents,
                        Err(e) => format!("Error reading file: {}", e),
                    }
                } else {
                    "Error: 'path' parameter is required".to_string()
                }
            }
            _ => format!("Unknown tool: {}", tool_name),
        }
    }
}

pub fn get_user_message() -> Result<String, Error> {
    let mut buffer = String::new();
    let user_input = io::stdin().read_line(&mut buffer);
    match user_input {
        Ok(_) => Ok(buffer.clone()),
        Err(e) => Err(e),
    }
}

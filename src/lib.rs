use anthropic_sdk::{
    Anthropic, ContentBlock, ContentBlockParam, MessageContent, MessageCreateBuilder, MessageParam,
    Role, Tool,
};
use serde_json::Value;
use std::{
    fs,
    io::{self, Error, Write},
};

pub struct Agent {
    client: Anthropic,
    tools: Vec<Tool>,
}

impl Agent {
    pub fn new(client: Anthropic, tools: Vec<Tool>) -> Self {
        Agent { client, tools }
    }

    pub async fn run(&self) {
        let mut conversation: Vec<MessageParam> = Vec::new();
        println!("Chat with Claude (use ctrl-c to exit)");

        loop {
            // Get user input
            print!("\x1b[94mYou\x1b[0m: ");
            io::stdout().flush().unwrap_or(());

            let Ok(user_input) = get_user_message() else {
                eprintln!("Oops, something went wrong!");
                return ();
            };

            let user_msg = MessageParam {
                role: Role::User,
                content: MessageContent::Text(user_input.trim().to_string()),
            };
            conversation.push(user_msg);

            // Agentic loop - keep calling Claude until no more tool uses
            loop {
                let mut builder = MessageCreateBuilder::new("claude-3-5-sonnet-latest", 1024)
                    .tools(self.tools.clone());

                for message in &conversation {
                    builder = builder.message(message.role.clone(), message.content.clone());
                }

                eprintln!("[DEBUG] Sending request to Claude...");
                match self.client.messages().create(builder.build()).await {
                    Ok(turn) => {
                        eprintln!("[DEBUG] Got response from Claude");
                        eprintln!("[DEBUG] Stop reason: {:?}", turn.stop_reason);
                        eprintln!("[DEBUG] Content blocks: {}", turn.content.len());

                        // Extract text for display
                        let assistant_text = turn
                            .content
                            .iter()
                            .filter_map(|block| {
                                if let ContentBlock::Text { text } = block {
                                    Some(text.as_str())
                                } else {
                                    None
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("");

                        if !assistant_text.is_empty() {
                            println!("\x1b[92mClaude\x1b[0m: {}", assistant_text);
                            io::stdout().flush().unwrap_or(());
                        }

                        // Store the full response content (including tool uses) in conversation
                        // Convert ContentBlock to ContentBlockParam
                        let content_params: Vec<ContentBlockParam> = turn
                            .content
                            .iter()
                            .filter_map(|block| match block {
                                ContentBlock::Text { text } => {
                                    Some(ContentBlockParam::Text { text: text.clone() })
                                }
                                ContentBlock::ToolUse { id, name, input } => {
                                    Some(ContentBlockParam::ToolUse {
                                        id: id.clone(),
                                        name: name.clone(),
                                        input: input.clone(),
                                    })
                                }
                                _ => None,
                            })
                            .collect();

                        let assistant_msg = MessageParam {
                            role: Role::Assistant,
                            content: content_params.into(),
                        };
                        conversation.push(assistant_msg);

                        // Check if Claude wants to use any tools
                        let tool_uses: Vec<_> = turn
                            .content
                            .iter()
                            .filter_map(|block| {
                                if let ContentBlock::ToolUse { id, name, input } = block {
                                    Some((id.clone(), name.clone(), input.clone()))
                                } else {
                                    None
                                }
                            })
                            .collect();

                        // If there are tool uses, execute them and continue the inner loop
                        if !tool_uses.is_empty() {
                            let mut tool_results = Vec::new();

                            for (tool_id, tool_name, tool_input) in tool_uses {
                                println!("\x1b[93m[Using tool: {}]\x1b[0m", tool_name);

                                let result = self.execute_tool(&tool_name, &tool_input);
                                tool_results.push(ContentBlockParam::ToolResult {
                                    tool_use_id: tool_id,
                                    content: Some(result),
                                    is_error: None,
                                });
                            }

                            // Add tool results to conversation
                            let tool_result_msg = MessageParam {
                                role: Role::User,
                                content: tool_results.into(),
                            };
                            conversation.push(tool_result_msg);

                            // Continue the inner loop to get Claude's response to the tool results
                            eprintln!("[DEBUG] Sent tool results, continuing inner loop...");
                            continue;
                        } else {
                            // No tool uses, Claude is done - break inner loop and prompt user again
                            eprintln!("[DEBUG] No tool uses, breaking to prompt user");
                            break;
                        }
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

use genai::Client;
use genai::chat::{ChatMessage, ChatRequest, Tool, ToolResponse};
use serde_json::Value;
use std::io::{self, Error, Write};

pub mod tools;
use tools::AgentTool;

pub struct Agent {
    client: Client,
    tools: Vec<Box<dyn AgentTool>>,
}

impl Agent {
    pub fn new(client: Client, tools: Vec<Box<dyn AgentTool>>) -> Self {
        Agent { client, tools }
    }

    fn tool_definitions(&self) -> Vec<Tool> {
        self.tools.iter().map(|t| t.definition()).collect()
    }

    /// Process a single message and return the final response.
    /// This method handles the full conversation loop including tool calls.
    pub async fn process_message(
        &self,
        message: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut chat_req =
            ChatRequest::new(vec![ChatMessage::user(message)]).with_tools(self.tool_definitions());

        loop {
            let chat_res = self
                .client
                .exec_chat("llama-3.3-70b-versatile", chat_req.clone(), None)
                .await?;

            let mut final_text = String::new();
            if let Some(content) = chat_res.first_text() {
                final_text = content.to_string();
            }

            let tool_calls = chat_res.into_tool_calls();

            if !tool_calls.is_empty() {
                let mut tool_responses = Vec::new();

                for tool_call in &tool_calls {
                    let result = self.execute_tool(&tool_call.fn_name, &tool_call.fn_arguments);
                    tool_responses.push(ToolResponse::new(tool_call.call_id.clone(), result));
                }

                chat_req = chat_req.append_message(tool_calls);
                for tool_response in tool_responses {
                    chat_req = chat_req.append_message(tool_response);
                }

                continue;
            }

            return Ok(final_text);
        }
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
                .with_tools(self.tool_definitions());

            loop {
                match self
                    .client
                    .exec_chat("llama-3.3-70b-versatile", chat_req.clone(), None)
                    .await
                {
                    Ok(chat_res) => {
                        if let Some(content) = chat_res.first_text() {
                            if !content.is_empty() {
                                println!("\x1b[92mAgent\x1b[0m: {}", content);
                                io::stdout().flush().unwrap_or(());
                            }
                        }

                        let tool_calls = chat_res.into_tool_calls();

                        if !tool_calls.is_empty() {
                            let mut tool_responses = Vec::new();

                            for tool_call in &tool_calls {
                                let result =
                                    self.execute_tool(&tool_call.fn_name, &tool_call.fn_arguments);

                                tool_responses
                                    .push(ToolResponse::new(tool_call.call_id.clone(), result));
                            }

                            chat_req = chat_req.append_message(tool_calls);
                            for tool_response in tool_responses {
                                chat_req = chat_req.append_message(tool_response);
                            }

                            continue;
                        }
                        break;
                    }
                    Err(e) => {
                        eprintln!("Error: {:?}", e);
                        break;
                    }
                }
            }
        }
    }

    fn execute_tool(&self, tool_name: &str, input: &Value) -> String {
        self.tools
            .iter()
            .find(|tool| tool.definition().name == tool_name)
            .map(|tool| tool.execute(input))
            .unwrap_or_else(|| format!("Unknown tool: {}", tool_name))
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

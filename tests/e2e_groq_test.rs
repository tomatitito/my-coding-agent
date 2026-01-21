use coding_agent::tools::{AgentTool, ReadFileTool};
use dotenvy::dotenv;
use genai::Client;
use genai::chat::{ChatMessage, ChatOptions, ChatRequest, ToolResponse};
use std::env;

#[tokio::test]
async fn test_groq_with_file_read() {
    dotenv().ok();

    if env::var("GROQ_API_KEY").is_err() {
        eprintln!("GROQ_API_KEY not set, skipping test");
        return;
    }

    let client = Client::default();

    let agent_tools: Vec<Box<dyn AgentTool>> = vec![Box::new(ReadFileTool)];
    let tools: Vec<_> = agent_tools.iter().map(|t| t.definition()).collect();

    let chat_req = ChatRequest::new(vec![ChatMessage::user(
        "Please read the file at path 'test_data.txt' using the read_file tool",
    )])
    .with_tools(tools);

    println!("\n[TEST] Sending request to Groq...");

    // Enable raw body capture for debugging
    let options = ChatOptions::default().with_capture_raw_body(true);

    // First API call - should return a tool call
    let chat_res = client
        .exec_chat("llama-3.3-70b-versatile", chat_req.clone(), Some(&options))
        .await;

    match chat_res {
        Ok(res) => {
            println!("[TEST] Got response from Groq");

            // Check for text content first
            if let Some(content) = res.first_text() {
                println!("[TEST] Text content: {}", content);
            }

            // Check for tool calls
            let tool_calls = res.into_tool_calls();

            println!("[TEST] Got {} tool calls", tool_calls.len());

            if !tool_calls.is_empty() {
                for tool_call in &tool_calls {
                    println!("[TEST] Tool call: {}", tool_call.fn_name);
                    println!("[TEST] Arguments: {}", tool_call.fn_arguments);

                    // Verify we got the read_file tool call
                    assert_eq!(tool_call.fn_name, "read_file");

                    // Execute the tool
                    let path = tool_call
                        .fn_arguments
                        .get("path")
                        .and_then(|p| p.as_str())
                        .expect("path argument should be present");

                    let file_contents =
                        std::fs::read_to_string(path).expect("should be able to read test file");

                    println!("[TEST] File contents: {}", file_contents);

                    // Create tool response
                    let tool_response = ToolResponse::new(tool_call.call_id.clone(), file_contents);

                    // Send tool response back to the model
                    let chat_req_with_response = chat_req
                        .clone()
                        .append_message(tool_calls.clone())
                        .append_message(tool_response);

                    println!("[TEST] Sending tool response back to Groq...");

                    // Second API call - should return final response
                    let final_res = client
                        .exec_chat("llama-3.3-70b-versatile", chat_req_with_response, None)
                        .await;

                    match final_res {
                        Ok(final_res) => {
                            if let Some(final_content) = final_res.first_text() {
                                println!("[TEST] Final response: {}", final_content);
                                assert!(
                                    !final_content.is_empty(),
                                    "Final response should not be empty"
                                );
                            } else {
                                panic!("Expected text content in final response");
                            }
                        }
                        Err(e) => {
                            panic!("Second API call failed: {:?}", e);
                        }
                    }
                }
            } else {
                println!("[TEST] No tool calls received, model responded directly");
            }
        }
        Err(e) => {
            panic!("First API call failed: {:?}", e);
        }
    }

    println!("[TEST] Test completed successfully!");
}

use coding_agent::{
    Agent,
    tools::{AgentTool, ReadFileTool},
};
use dotenvy::dotenv;
use genai::Client;
use std::env;

#[tokio::test]
async fn test_groq_with_file_read() {
    dotenv().ok();

    if env::var("GROQ_API_KEY").is_err() {
        eprintln!("GROQ_API_KEY not set, skipping test");
        return;
    }

    let client = Client::default();
    let tools: Vec<Box<dyn AgentTool>> = vec![Box::new(ReadFileTool)];

    let agent = Agent::new(client, tools);

    println!("\n[TEST] Sending request to agent...");

    let response = agent
        .process_message("Please read the file at path 'test_data.txt' using the read_file tool")
        .await
        .expect("Agent should process message successfully");

    println!("[TEST] Agent response: {}", response);

    assert!(!response.is_empty(), "Agent response should not be empty");

    println!("[TEST] Test completed successfully!");
}

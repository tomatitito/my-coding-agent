use coding_agent::Agent;
use coding_agent::tools::read_file_tool;
use dotenvy::dotenv;
use genai::Client;
use std::env;

#[tokio::main]
async fn main() {
    dotenv().ok();

    // Verify GROQ_API_KEY is set
    env::var("GROQ_API_KEY").expect("GROQ_API_KEY must be set");

    let client = Client::default();

    // Define tools
    let tools = vec![read_file_tool()];

    let agent = Agent::new(client, tools);
    agent.run().await;
}

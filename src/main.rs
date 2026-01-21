use coding_agent::Agent;
use coding_agent::tools::ReadFileTool;
use dotenvy::dotenv;
use genai::Client;
use std::env;

#[tokio::main]
async fn main() {
    dotenv().ok();

    env::var("GROQ_API_KEY").expect("GROQ_API_KEY must be set");

    let client = Client::default();

    let tools = vec![Box::new(ReadFileTool) as Box<dyn coding_agent::tools::AgentTool>];

    let agent = Agent::new(client, tools);
    agent.run().await;
}

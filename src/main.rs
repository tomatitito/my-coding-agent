use anthropic_sdk::Anthropic;
use coding_agent::Agent;
use dotenvy::dotenv;
use std::env;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let anthropic_api_key = env::var("ANTHROPIC_API_KEY").expect("ANTHROPIC_API_KEY: ");

    if let Ok(client) = Anthropic::new(anthropic_api_key) {
        let agent = Agent::new(client);
        agent.run().await;
    };
    println!("Never actually get here");
}

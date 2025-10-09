use std::env;

use dotenvy::dotenv;
use anthropic_sdk::Anthropic;
use coding_agent::{get_user_message, Agent};

#[tokio::main]
async fn main() {
    dotenv().ok();
    let anthropic_api_key = env::var("ANTHROPIC_API_KEY").expect("ANTHROPIC_API_KEY: ");
    
    if let Ok(client) = Anthropic::new(anthropic_api_key){
        let agent = Agent::new(client);
        if let Ok((s, b))  = get_user_message(){
            println!("{s}");
            let answer =agent.run(s).await;
            if let Ok(answer) = answer {
                println!("{answer}");
            }
        };
    };
    println!("Hello, world!");
}

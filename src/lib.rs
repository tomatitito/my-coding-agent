use anthropic_sdk::{client, Anthropic, AnthropicError, MessageContent, MessageCreateBuilder, MessageParam};
use std::io::{self, Error};

pub struct Agent {
    client: Anthropic,
}

impl Agent {
    pub fn new(client: Anthropic) -> Self {
        Agent { client }
    }

    pub async fn run(&self, message: String) -> Result<String, AnthropicError> {
        let conversation: Vec<MessageParam> = Vec::new();
        println!("Chat with Claude (use ctrl-c to exit)");

        loop {
            eprint!("\x1b[94mYou\x1b[0m: ");
            if let Ok((user_input, b)) = get_user_message() {
                self
                    .client
                    .messages()
                    .create(
                        MessageCreateBuilder::new("claude-2", 1024)
                            .user(user_input)
                            .build(),
                    )
                    .await?;
                {
                    println!("{}", "hurz");
                }
            }
        }
    }
}

pub fn get_user_message() -> Result<(String, bool), Error> {
    let mut buffer = String::new();
    let user_input = io::stdin().read_line(&mut buffer);
    match user_input {
        Ok(_) => Ok((buffer.clone(), buffer.is_empty())),
        Err(e) => Err(e),
    }
}

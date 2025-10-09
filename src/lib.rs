use anthropic_sdk::{
    Anthropic, AnthropicError, Message, MessageContent, MessageCreateBuilder, MessageParam, client,
};
use std::io::{self, Error};

pub struct Agent {
    client: Anthropic,
}

impl Agent {
    pub fn new(client: Anthropic) -> Self {
        Agent { client }
    }

    pub async fn run(&self, message: String) {
        let mut conversation: Vec<Message> = Vec::new();
        println!("Chat with Claude (use ctrl-c to exit)");

        loop {
            eprint!("\x1b[94mYou\x1b[0m: ");
            if let Ok((user_input, b)) = get_user_message() {
                if let Ok(turn) = self
                    .client
                    .messages()
                    .create(
                        MessageCreateBuilder::new("claude-3-5-sonnet-latest", 1024)
                            .user(user_input)
                            .build(),
                    )
                    .await
                {
                    conversation.push(turn.clone());
                    println!("{:?}", turn.content.last().unwrap());
                }
            } else {
                eprintln!("Oops, something went wrong!")
            }
        }
    }
    // fn run_inference(&self, conversation: Vec<Message>) -> Result<String, AnthropicError> {
    //     todo!("Implement run_inference")
    // }
}

pub fn get_user_message() -> Result<(String, bool), Error> {
    let mut buffer = String::new();
    let user_input = io::stdin().read_line(&mut buffer);
    match user_input {
        Ok(_) => Ok((buffer.clone(), buffer.is_empty())),
        Err(e) => Err(e),
    }
}

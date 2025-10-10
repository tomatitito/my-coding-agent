use anthropic_sdk::{
    Anthropic, AnthropicError, ContentBlock, ContentBlockParam, Message, MessageContent,
    MessageCreateBuilder, MessageParam, Role, client,
};
use std::io::{self, Error, Write};

pub struct Agent {
    client: Anthropic,
}

impl Agent {
    pub fn new(client: Anthropic) -> Self {
        Agent { client }
    }

    pub async fn run(&self, message: String) {
        let mut conversation: Vec<MessageParam> = Vec::new();
        println!("Chat with Claude (use ctrl-c to exit)");

        loop {
            print!("\x1b[94mYou\x1b[0m: ");
            io::stdout().flush().unwrap_or(());
            
            if let Ok((user_input, b)) = get_user_message() {
                let user_msg = MessageParam {
                    role: Role::User,
                    content: MessageContent::Text(user_input.trim().to_string()),
                };
                conversation.push(user_msg.clone());

                let mut builder = MessageCreateBuilder::new("claude-3-5-sonnet-latest", 1024);

                for message in &conversation {
                    builder = builder.message(message.role.clone(), message.content.clone());
                }

                if let Ok(turn) = self.client.messages().create(builder.build()).await {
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

                    println!("\x1b[92mClaude\x1b[0m: {}", assistant_text);
                    io::stdout().flush().unwrap_or(());
                    
                    let assistant_msg = MessageParam {
                        role: Role::Assistant,
                        content: MessageContent::Text(assistant_text),
                    };
                    conversation.push(assistant_msg.clone());
                }
            } else {
                eprintln!("Oops, something went wrong!")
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

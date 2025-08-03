mod command_handler;
mod commands;

use twitch_irc::login::StaticLoginCredentials;
use twitch_irc::{ClientConfig, TwitchIRCClient, SecureTCPTransport};
use tokio_stream::wrappers::UnboundedReceiverStream;
use tokio_stream::StreamExt;
use dotenv::dotenv;
use std::env;
use crate::command_handler::{CommandHandler, CommandResponseCallback};
use std::sync::Arc;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let bot_username = env::var("BOT_USERNAME").expect("Missing BOT_USERNAME");
    let oauth_token = env::var("OAUTH_TOKEN").expect("Missing OAUTH_TOKEN");
    let channel = env::var("CHANNEL").expect("Missing CHANNEL");

    let credentials = StaticLoginCredentials::new(
        bot_username.clone(),
        Some(oauth_token.trim_start_matches("oauth:").to_owned())
    );

    let config = ClientConfig::new_simple(credentials);

    let (incoming_messages, client) =
        TwitchIRCClient::<SecureTCPTransport, StaticLoginCredentials>::new(config);

    client.join(channel.clone());

    println!(
        "Bot connected as'{}' and listening on: {}",
        bot_username, channel
    );

    let client_sender = client.clone();
    let mut incoming_messages = UnboundedReceiverStream::new(incoming_messages);

    while let Some(message) = incoming_messages.next().await {
        if let twitch_irc::message::ServerMessage::Privmsg(msg) = message {
            let user = msg.sender.login.clone();
            let msg_channel = msg.channel_login.clone();
            let content = msg.message_text.clone();
            let client_sender = client_sender.clone();

            let responder_channel = msg_channel.clone(); // Clonamos aquí

            let responder: CommandResponseCallback = Arc::new(move |response: String| {
                let client_sender = client_sender.clone();
                let responder_channel = responder_channel.clone();
                Box::pin(async move {
                    if let Err(e) = client_sender.say(responder_channel, response).await {
                        eprintln!("Error sending message: {e}");
                    }
                })
            });

            CommandHandler::handle_message_with_responder(
                &user,
                &msg_channel,
                &content,
                responder,
            ).await;
        }
    }
}
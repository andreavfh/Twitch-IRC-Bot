use async_trait::async_trait;
use crate::command_handler::{Command, CommandContext};
use crate::register_command;

#[derive(Default)]
pub struct Ping;

#[async_trait]
impl Command for Ping {
    fn name(&self) -> &'static str { "ping" }
    fn description(&self) -> &'static str { "Reply pong" }
    async fn execute(&self, ctx: CommandContext<'_>) {
        let _ = (ctx.respond)("Pong!".to_owned()).await;
    }
}

register_command!(Ping);
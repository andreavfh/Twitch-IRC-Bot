use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use once_cell::sync::Lazy;
use inventory;
use std::future::Future;
use std::pin::Pin;

pub type CommandResponseCallback = Arc<dyn Fn(String) -> Pin<Box<dyn Future<Output = ()> + Send>> + Send + Sync>;

pub struct CommandContext<'a> {
    pub user: &'a str,
    pub channel: &'a str,
    pub args: Vec<&'a str>,
    pub respond: CommandResponseCallback,
}

#[async_trait]
pub trait Command: Sync + Send {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    async fn execute(&self, ctx: CommandContext<'_>);
}

pub struct CommandRegistration {
    pub ctor: fn() -> Box<dyn Command>,
}

inventory::collect!(CommandRegistration);

#[macro_export]
macro_rules! register_command {
    ($cmd:ty) => {
        inventory::submit! {
            $crate::command_handler::CommandRegistration {
                ctor: || Box::new(<$cmd>::default()),
            }
        }
    };
}

static COMMANDS: Lazy<HashMap<&'static str, Arc<Box<dyn Command>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    for reg in inventory::iter::<CommandRegistration> {
        let cmd = (reg.ctor)();
        map.insert(cmd.name(), Arc::new(cmd));
    }
    map
});

pub struct CommandHandler;

impl CommandHandler {
    pub fn get(name: &str) -> Option<Arc<Box<dyn Command>>> {
        COMMANDS.get(name).cloned()
    }

    pub async fn handle_message_with_responder(
        user: &str,
        channel: &str,
        message: &str,
        respond: CommandResponseCallback,
    ) {

        if let Some(stripped) = message.strip_prefix('!') {
            let mut parts = stripped.split_whitespace();
            if let Some(cmd_name) = parts.next() {
                if let Some(cmd) = Self::get(cmd_name) {
                    let ctx = CommandContext {
                        user,
                        channel,
                        args: parts.collect(),
                        respond,
                    };
                    cmd.execute(ctx).await;
                }
            }
        }
    }
}
use std::io;

use clap::{ Parser, Subcommand, ValueEnum };

#[path = "commands/install.rs"]
mod install;
#[path = "commands/init.rs"]
mod init;
#[path = "commands/arg/cursor.rs"]
mod cursor;
#[path = "commands/arg/learn.rs"]
mod learn;
#[path = "commands/arg/dev.rs"]
mod dev;
#[path = "commands/directory.rs"]
mod directory;
#[path = "commands/update.rs"]
mod update;

#[derive(Parser)]
#[command(name = "relictra", version, about)]
struct Cli {
    #[command(subcommand)]
    commands: Commands
}

#[derive(Subcommand)]
enum Commands {
    Install,
    Init {
        #[arg(long, value_enum)]
        agent: Agent,
        #[arg(long, value_enum)]
        level: Option<Level>
    },
    Update,
}

#[derive(Clone, ValueEnum, Debug)]
enum Agent {
    Cursor,
    Codex,
    Claude,
    OpenCode,
}
#[derive(Clone, ValueEnum)]
enum Level {
    Learn,
    Dev,
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();
    match cli.commands {
        Commands::Install => {
            install::install()?;
            println!("Установка архитектуры выполнена успешно.");
        },
        Commands::Init { agent, level } => {
            init::init(&agent, level)?;
            println!("Инициализация инструкций для {:?} прошла успешно.", agent);
        },
        Commands::Update => {
            update::update()?;
            println!("Обновление архитектуры прошло успешно.");
        }
    }
    Ok(())
}
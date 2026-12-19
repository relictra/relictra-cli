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
}

#[derive(Clone, ValueEnum)]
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

fn main() {
    let cli = Cli::parse();
    match cli.commands {
        Commands::Install => {
            let _ = install::install();
        },
        Commands::Init { agent, level } => {
            let _ = init::init(agent, level);
        }
        
    }
}
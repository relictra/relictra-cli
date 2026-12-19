use std::{ fs, io, path };
use crate::{ Agent, Level, dev, learn, directory, cursor };

pub fn init(agent: Agent, level: Option<Level>) -> io::Result<()>{
    let claude_rules = path::PathBuf::from("CLAUDE.md");
    if !claude_rules.is_file() {
        fs::write(claude_rules, "@AGENTS.md")?;
    }
    
    create_core()?;
    
    if let Some(level) = level {
        match agent {
            Agent::Cursor => {
                cursor::cursor_init(level)?;
            }
            Agent::Codex | Agent::OpenCode | Agent::Claude => {
                create_agent_rules(level)?;
            }
        }
    }


    Ok(())
}

fn create_core() -> io::Result<()> {
    let destination = path::PathBuf::from("AGENTS.md");
    let relictra_path = directory::ensure_app_dir()?;
    fs::copy(relictra_path
        .join("architecture")
        .join("ai")
        .join("relictra-core.md"), destination)?;
    Ok(())
}

fn create_agent_rules(level: Level) -> io::Result<()> {
    let dir_core = relictra_path()?;
    let core_str = fs::read_to_string(dir_core)?;
    let rules_file_name = "AGENTS.md";

    match level {
        Level::Learn => {
            let dir_learn = learn::learn_path()?;
            let learn_str = fs::read_to_string(dir_learn)?;
        
            let agent_str = format!("{} <!-- relictra:level:start --> {} <!-- relictra:level:end -->", &core_str, learn_str);
            fs::write(rules_file_name, agent_str)?;
        },
        Level::Dev => {
            let dir_dev = dev::dev_path()?;
            let dev_str = fs::read_to_string(dir_dev)?;
        
            let agent_str = format!("{} <!-- relictra:level:start --> {} <!-- relictra:level:end -->", &core_str, dev_str);
            fs::write(rules_file_name, agent_str)?;
        },
    }
    
    Ok(())
}

fn relictra_path() -> io::Result<path::PathBuf> {
    let dir = directory::ensure_app_dir()?;
    let relictra_path = path::PathBuf::from(dir)
        .join("architecture")
        .join("ai")
        .join("relictra-core.md");
    Ok(relictra_path)
}
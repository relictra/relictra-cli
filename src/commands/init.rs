use std::{ fs, io, path };
use crate::{ Agent, Level, dev, learn, directory, cursor, install };

const RELICTRA_CORE_START: &str = "<!-- relictra:core:start -->";
const RELICTRA_CORE_END: &str = "<!-- relictra:core:end -->";
const RELICTRA_LEVEL_START: &str = "<!-- relictra:level:start -->";
const RELICTRA_LEVEL_END: &str = "<!-- relictra:level:end -->";

pub fn init(agent: &Agent, level: Option<Level>) -> io::Result<()>{
    let relictra_dir = directory::ensure_app_dir()?;
    if !relictra_dir.is_dir() { // Check whether the main project catalogue for .relictra/ exists
        install::install()?;
    }
    
    if let Agent::Claude = agent {
        let claude_md = path::PathBuf::from("CLAUDE.md");
        if !claude_md.is_file() {
            fs::write(&claude_md, "@AGENTS.md")?;
        } 
        let claude_str = fs::read_to_string(&claude_md)?;
        if !claude_str.contains("@AGENTS.md") {
            let agent_str = format!("{} \n@AGENTS.md", claude_str);
            fs::write(claude_md, agent_str)?;
        }
        create_core()?;
    } else if let Agent::Cursor = agent {
        cursor::cursor_init(&level)?;
    } else {
        create_core()?;
    }
    
    if let Some(level) = level {
        if matches!(agent, 
            Agent::Codex | 
            Agent::OpenCode | 
            Agent::Claude) {
            create_agent_rules(level)?;
        }
    }


    Ok(())
}

fn create_core() -> io::Result<()> {
    let destination = path::PathBuf::from("AGENTS.md");
    let relictra_core = relictra_path()?;
    if !destination.is_file() {
        fs::copy(&relictra_core, &destination)?;
    } 
    let other_rules = fs::read_to_string(&destination)?;
    if !other_rules.contains(RELICTRA_CORE_START) && !other_rules.contains(RELICTRA_CORE_END) {
        let core_str = fs::read_to_string(&relictra_core)?;
        let rules = format!("{} \n<!-- relictra:core:start --> \n{} \n<!-- relictra:core:end -->\n", other_rules, core_str);
        fs::write(destination, rules)?;
    }
    
    Ok(())
}

fn create_agent_rules(level: Level) -> io::Result<()> {
    let rules_md = path::PathBuf::from("AGENTS.md");
    let agents_rules_str = fs::read_to_string(rules_md)?;
    let rules_file_name = "AGENTS.md";

    if !agents_rules_str.contains(RELICTRA_LEVEL_START) && !agents_rules_str.contains(RELICTRA_LEVEL_END) {
        match level {
            Level::Learn => {
                let dir_learn = learn::learn_path()?;
                let learn_str = fs::read_to_string(dir_learn)?;
            
                let agent_str = format!("{} <!-- relictra:level:start --> \n{} \n<!-- relictra:level:end -->", &agents_rules_str,
                learn_str);
                fs::write(rules_file_name, agent_str)?;
            },
            Level::Dev => {
                let dir_dev = dev::dev_path()?;
                let dev_str = fs::read_to_string(dir_dev)?;
            
                let agent_str = format!("{} <!-- relictra:level:start --> \n{} \n<!-- relictra:level:end -->", &agents_rules_str, dev_str);
                fs::write(rules_file_name, agent_str)?;
            },
        }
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
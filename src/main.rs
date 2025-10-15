use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use serde_json::Value;
use std::fs;
use std::io::stdout;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mcp_path = get_mcp_path()?;
    
    if !mcp_path.exists() {
        eprintln!("MCP config file not found at: {}", mcp_path.display());
        return Ok(());
    }

    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen)?;

    let mut selected = 0;
    
    loop {
        let content = fs::read_to_string(&mcp_path)?;
        let mut json: Value = serde_json::from_str(&content)?;
        
        display_tui(&json, selected)?;
        
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Up => {
                    if selected > 0 {
                        selected -= 1;
                    }
                }
                KeyCode::Down => {
                    let server_count = get_server_count(&json);
                    if selected < server_count - 1 {
                        selected += 1;
                    }
                }
                KeyCode::Char(' ') => {
                    if toggle_server(&mut json, selected) {
                        let updated = serde_json::to_string_pretty(&json)?;
                        fs::write(&mcp_path, updated)?;
                    }
                }
                KeyCode::Char('q') | KeyCode::Esc => break,
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen)?;
    Ok(())
}

fn get_mcp_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let home = std::env::var("HOME")?;
    Ok(PathBuf::from(home).join(".aws/amazonq/mcp.json"))
}

fn display_tui(json: &Value, selected: usize) -> Result<(), Box<dyn std::error::Error>> {
    execute!(stdout(), crossterm::terminal::Clear(crossterm::terminal::ClearType::All))?;
    execute!(stdout(), crossterm::cursor::MoveTo(0, 0))?;
    
    println!("MCP Server Management (Use ↑↓ to navigate, SPACE to toggle, q to quit)\r");
    println!("================================================================\r");
    println!("\r");
    
    if let Some(servers) = json.get("mcpServers").and_then(|s| s.as_object()) {
        for (i, (name, config)) in servers.iter().enumerate() {
            let is_disabled = config.get("disabled").and_then(|d| d.as_bool()).unwrap_or(false);
            let status = if is_disabled { "DISABLED" } else { "ENABLED " };
            let marker = if i == selected { ">" } else { " " };
            println!("{} {} [{}]\r", marker, name, status);
        }
    }
    
    Ok(())
}

fn get_server_count(json: &Value) -> usize {
    json.get("mcpServers")
        .and_then(|s| s.as_object())
        .map(|s| s.len())
        .unwrap_or(0)
}

fn toggle_server(json: &mut Value, target_index: usize) -> bool {
    if let Some(servers) = json.get_mut("mcpServers").and_then(|s| s.as_object_mut()) {
        if let Some((_, config)) = servers.iter_mut().nth(target_index) {
            let current_disabled = config.get("disabled").and_then(|d| d.as_bool()).unwrap_or(false);
            config.as_object_mut().unwrap().insert("disabled".to_string(), Value::Bool(!current_disabled));
            return true;
        }
    }
    false
}

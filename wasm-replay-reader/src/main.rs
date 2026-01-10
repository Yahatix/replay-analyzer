mod parser;
mod reader;
use crate::parser::Parser;
use std::fs;
use std::path::PathBuf;

fn get_replay_dir() -> PathBuf {
    // Nutze CARGO_MANIFEST_DIR um das richtige Verzeichnis zu finden
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest_dir).join("replayFiles")
}

fn process_replay_files(replay_dir: &PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let output_dir = replay_dir.join("output");
    
    // Erstelle output-Verzeichnis falls es nicht existiert
    fs::create_dir_all(&output_dir)?;

    for entry in fs::read_dir(replay_dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.is_dir() || !path.extension().map_or(false, |ext| ext == "replay") {
            continue;
        }

        let file_name = path.file_name().unwrap().to_string_lossy().to_string();
        println!("Processing replay file: {}", file_name);
        
        let file_contents = fs::read(&path)?;
        let mut parser = Parser::new(file_contents);
        parser.parse()?;
        
        let output_path = output_dir.join(format!("{}.json", file_name));
        fs::write(output_path, serde_json::to_string_pretty(&parser)?)?;
    }
    
    Ok(())
}

pub fn main() {
    let replay_dir = get_replay_dir();
    if let Err(e) = process_replay_files(&replay_dir) {
        eprintln!("Error processing replay files: {}", e);
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replay_processing() {
        let replay_dir = get_replay_dir();
        match process_replay_files(&replay_dir) {
            Ok(_) => println!("Test passed"),
            Err(e) => panic!("Test failed: {}", e),
        }
    }
}

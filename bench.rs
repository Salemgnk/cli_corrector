use std::time::Instant;
use std::collections::HashSet;
use std::env;
use std::fs;

fn load_available_commands_old() -> Vec<String> {
    let mut commands = HashSet::new();
    if let Ok(path_var) = env::var("PATH") {
        for path in env::split_paths(&path_var) {
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let Some(name_str) = path.file_name().and_then(|f| f.to_str()) {
                            commands.insert(name_str.to_string());
                        }
                    }
                }
            }
        }
    }
    commands.into_iter().collect()
}

fn load_available_commands_new() -> Vec<String> {
    let mut commands = HashSet::new();
    if let Ok(path_var) = env::var("PATH") {
        for path in env::split_paths(&path_var) {
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    let is_file = match entry.file_type() {
                        Ok(ft) if ft.is_symlink() => entry.path().is_file(),
                        Ok(ft) => ft.is_file(),
                        Err(_) => false,
                    };
                    if is_file {
                        if let Some(name_str) = entry.file_name().to_str() {
                            commands.insert(name_str.to_string());
                        }
                    }
                }
            }
        }
    }
    commands.into_iter().collect()
}

fn main() {
    let start = Instant::now();
    for _ in 0..100 {
        load_available_commands_old();
    }
    let duration_old = start.elapsed();
    println!("Old: {:?}", duration_old);

    let start = Instant::now();
    for _ in 0..100 {
        load_available_commands_new();
    }
    let duration_new = start.elapsed();
    println!("New: {:?}", duration_new);
}

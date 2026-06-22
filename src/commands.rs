use std::env;
use std::fs;

use strsim::levenshtein;

pub fn load_available_commands() -> Vec<String> {
    let mut commands = Vec::new();

    if let Ok(path_var) = env::var("PATH") {
        for path in env::split_paths(&path_var) {
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    // Bolt Performance Optimization:
                    // Use `entry.file_type()` to avoid expensive blocking `stat` calls,
                    // falling back to `entry.path().is_file()` only for symlinks.
                    let is_file = match entry.file_type() {
                        Ok(ft) => ft.is_file() || (ft.is_symlink() && entry.path().is_file()),
                        Err(_) => false,
                    };
                    if is_file {
                        if let Some(name_str) = entry.file_name().to_str() {
                            // En Rust, la vérification d'exécutabilité dépend de l'OS.
                            // Pour faire simple, on ajoute tous les fichiers du $PATH
                            // On pourrait affiner avec std::os::unix::fs::PermissionsExt
                            commands.push(name_str.to_string());
                        }
                    }
                }
            }
        }
    }

    // Bolt Performance Optimization:
    // Sorting and deduplicating a Vec is faster than inserting into a HashSet
    // because it avoids hashing overhead and improves cache locality.
    commands.sort_unstable();
    commands.dedup();
    commands
}

pub fn suggest_command_local(mistyped: &str, commands: &[String]) -> Option<String> {
    // Quelques corrections connues qu'on peut hardcoder ou charger depuis la config
    let known_corrections: [(&str, &str); 7] = [
        ("gti", "git"),
        ("grpe", "grep"),
        ("cd..", "cd .."),
        ("mkaedir", "mkdir"),
        ("clera", "clear"),
        ("pyhton", "python"),
        ("exiy", "exit"),
    ];

    for (k, v) in known_corrections.iter() {
        if *k == mistyped {
            return Some(v.to_string());
        }
    }

    let mut best_match = None;
    let mut best_score = usize::MAX; // distance la plus petite = meilleur score

    for cmd in commands {
        // Bolt Performance Optimization:
        // Si la commande est beaucoup plus longue ou plus courte, on ignore.
        // Perform this O(1) length check BEFORE the expensive O(M*N) levenshtein distance calculation.
        if (cmd.len() as isize - mistyped.len() as isize).abs() > 3 {
            continue;
        }

        let distance = levenshtein(mistyped, cmd);

        // 3 est un seuil arbitraire pour la distance de Levenshtein
        if distance < best_score && distance <= 3 {
            best_score = distance;
            best_match = Some(cmd.clone());
        }
    }

    best_match
}

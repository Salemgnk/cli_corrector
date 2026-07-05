use std::env;
use std::fs;

use strsim::levenshtein;

pub fn load_available_commands() -> Vec<String> {
    // Bolt Performance Optimization:
    // Use Vec instead of HashSet for bulk loading, followed by sort_unstable() and dedup().
    let mut commands = Vec::new();

    if let Ok(path_var) = env::var("PATH") {
        for path in env::split_paths(&path_var) {
            if let Ok(entries) = fs::read_dir(path) {
                for entry in entries.flatten() {
                    // Bolt Performance Optimization:
                    // Avoid constructing PathBuf and calling is_file() which invokes stat.
                    // Use entry.file_type() instead, and fallback to path().is_file() for symlinks.
                    if let Ok(file_type) = entry.file_type() {
                        if file_type.is_file() || (file_type.is_symlink() && entry.path().is_file())
                        {
                            if let Ok(name_str) = entry.file_name().into_string() {
                                // En Rust, la vérification d'exécutabilité dépend de l'OS.
                                // Pour faire simple, on ajoute tous les fichiers du $PATH
                                // On pourrait affiner avec std::os::unix::fs::PermissionsExt
                                commands.push(name_str);
                            }
                        }
                    }
                }
            }
        }
    }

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

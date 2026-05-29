## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-29 - Directory Traversal Performance in Rust
**Learning:** In Rust, checking `entry.path().is_file()` during directory traversal triggers expensive `stat` system calls and allocates a `PathBuf`. Using `entry.file_type().is_file()` combined with `entry.file_name()` utilizes information often already provided by the OS directory entry (e.g., on Linux), significantly reducing execution time.
**Action:** When scanning directories (like parsing the `$PATH`), always use `entry.file_type()` and `entry.file_name()`. Only fallback to `entry.path().is_file()` if `entry.file_type()` indicates a symlink.

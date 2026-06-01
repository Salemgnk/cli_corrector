## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-17 - Optimize PATH Traversal with entry.file_type()
**Learning:** In Rust, iterating over `$PATH` entries using `entry.path().is_file()` triggers expensive blocking `stat` system calls and creates unnecessary `PathBuf` allocations for every entry. `entry.file_type()` gets the file type directly from the directory iteration, skipping the `stat` call entirely on most systems (excluding symlinks).
**Action:** When performing directory traversals, especially on large directories like those in `$PATH`, always prioritize `entry.file_type()` over `entry.path().is_file()` and only fallback to path-based checks when `file_type.is_symlink()` is true.

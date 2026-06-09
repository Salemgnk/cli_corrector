## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-11-20 - Fast Directory Traversal in Rust
**Learning:** Checking `entry.path().is_file()` during directory traversal triggers an expensive `stat` system call for every file, creating a major performance bottleneck, especially when scanning directories with many files like those in the `$PATH`. In contrast, `entry.file_type()` often retrieves the file type directly from the directory entry (e.g., via `dirent.d_type` on Unix), avoiding the `stat` call entirely.
**Action:** When scanning directories, always use `entry.file_type()` to determine if an entry is a file or a directory. Fallback to `entry.path().is_file()` only for symlinks, where resolving the target is necessary. Additionally, avoid allocating a new `PathBuf` when checking names by using `entry.file_name()` instead of `entry.path().file_name()`.

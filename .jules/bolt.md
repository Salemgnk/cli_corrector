## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-07 - Directory Traversal Performance in Rust
**Learning:** When scanning large directories like those in the `$PATH` environment variable, using `entry.path().is_file()` introduces significant latency by triggering blocking `stat` system calls for every entry. Checking executable permissions with `entry.metadata()` or `PermissionsExt` does the same. Using `entry.file_type()` utilizes cached `readdir` data on Unix, bypassing the system call overhead for a measurable performance gain.
**Action:** Always use `entry.file_type()` and `entry.file_name()` during directory traversal to avoid redundant `stat` system calls and `PathBuf` allocations, falling back to `entry.path().is_file()` only for resolving symlinks.

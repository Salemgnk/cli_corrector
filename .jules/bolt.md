## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-08 - Directory Traversal Performance in PATH Scanning
**Learning:** Using `entry.path().is_file()` or `std::os::unix::fs::PermissionsExt` to check for executable files during $PATH scanning triggers expensive `stat` system calls for every file. Using `entry.file_type()` and `entry.file_name()` instead relies on the OS `dirent` structure, avoiding the system call and `PathBuf` allocation, significantly reducing I/O latency.
**Action:** Always use `entry.file_type()` and `entry.file_name()` for directory traversal instead of constructing `PathBuf`s or calling `entry.metadata()`, falling back to `entry.path().is_file()` only for symlinks.

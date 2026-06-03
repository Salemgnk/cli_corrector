## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-03 - Avoiding Unnecessary stat System Calls
**Learning:** In `load_available_commands`, using `entry.path().is_file()` triggers expensive `stat` system calls that severely impact performance during directory traversal, because it checks the target of symlinks.
**Action:** Always use `entry.file_type()` to inspect directory entries, and avoid `entry.path()` to prevent unnecessary `PathBuf` allocations. Fallback to `entry.path().is_file()` only for resolving symlinks when necessary.

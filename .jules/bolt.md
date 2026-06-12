## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-12 - Avoiding Redundant `stat` Calls in Directory Traversal
**Learning:** Using `entry.path().is_file()` during directory traversal triggers unnecessary `stat` system calls and `PathBuf` allocations for every entry. In `load_available_commands`, this significantly degraded the performance of `$PATH` scanning.
**Action:** Always prefer `entry.file_type()` and `entry.file_name()` for filtering directory entries, which use metadata already provided by the OS. Only fallback to `entry.path().is_file()` when dealing with symlinks.

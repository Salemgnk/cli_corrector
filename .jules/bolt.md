## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.
## 2024-06-04 - Optimizing Directory Traversal for PATH Scanning
**Learning:** When scanning the PATH environment variable, using `entry.path().is_file()` and `entry.path().file_name()` causes redundant blocking `stat` system calls and unnecessary `PathBuf` allocations. Using `entry.file_type()` and `entry.file_name()` avoids these overheads, dramatically reducing scanning time (e.g., from ~900ms to ~17ms).
**Action:** Always use `entry.file_type()` and `entry.file_name()` instead of `entry.path().is_file()` and `entry.path().file_name()` when performing directory traversal. Fall back to `entry.path().is_file()` only if dealing with a symlink.

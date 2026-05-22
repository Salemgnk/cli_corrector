## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-22 - Avoid Stat System Calls During Directory Traversal
**Learning:** Using `entry.path().is_file()` during directory traversal (like scanning `$PATH`) triggers expensive blocking `stat` system calls because it requires constructing the full path and resolving metadata. The file type is actually provided by the underlying OS `dirent` structure and can be accessed in O(1) time using `entry.file_type()`.
**Action:** When performing directory traversal in Rust, always use `entry.file_type()` and `entry.file_name()` to check file attributes. Fallback to the expensive `entry.path().is_file()` only when dealing with symlinks that need to be resolved to verify the target.

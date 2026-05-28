## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-28 - Optimize Directory Traversal Checks
**Learning:** When scanning large directories like those in the `$PATH`, using `entry.path().is_file()` or `entry.path().file_name()` introduces significant latency. `entry.path()` creates a new `PathBuf` allocation, and `is_file()` performs an expensive, blocking `stat` system call. In contrast, `entry.file_type()` often returns the type cached from the `readdir` call itself (on modern OSes), and `entry.file_name()` accesses the string slice directly without allocations.
**Action:** Always prefer `entry.file_type()` and `entry.file_name()` over `entry.path().is_file()` and `entry.path().file_name()` when traversing directories. Only use `entry.path().is_file()` as a fallback when `entry.file_type()` indicates a symlink.

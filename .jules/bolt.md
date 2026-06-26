## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-26 - Faster Directory Traversal and Deduplication
**Learning:** Using `entry.path().is_file()` during directory traversal triggers expensive `stat` system calls. Using a `HashSet` for deduplicating strings is also slower than appending to a `Vec` and calling `sort_unstable()` and `dedup()`.
**Action:** Always use `entry.file_type()` and `entry.file_name()` to avoid `stat` calls and `PathBuf` allocations unless following a symlink. Prefer `Vec` with sort/dedup for bulk deduplication of strings.

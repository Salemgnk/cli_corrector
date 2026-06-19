## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-19 - Efficient Directory Traversal and Deduplication
**Learning:** In `load_available_commands`, using `entry.path().is_file()` triggers expensive `stat` system calls. Also, when collecting and deduplicating large string sets (like $PATH commands), appending to a `Vec` and using `sort_unstable().dedup()` is significantly faster than using `HashSet`.
**Action:** Use `entry.file_type()` directly from the directory entry to avoid `stat` calls, falling back to `path().is_file()` only for symlinks. Prefer `Vec` with sorting for bulk deduplication instead of `HashSet`.

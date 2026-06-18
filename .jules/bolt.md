## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-18 - Optimize directory traversal and deduplication in load_available_commands
**Learning:** Using `path.is_file()` during directory traversal triggers expensive blocking `stat` system calls. Additionally, collecting strings into a `HashSet` for deduplication is measurably slower than appending to a `Vec` and using `sort_unstable()` followed by `dedup()`.
**Action:** Always use `entry.file_type()` to avoid redundant `stat` calls, and prefer `Vec` with sorting for deduplication of large string sets over `HashSet` when performance is critical.

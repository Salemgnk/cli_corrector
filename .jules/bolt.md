## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.
## 2024-06-27 - Optimize Directory Traversal in $PATH scanning
**Learning:** During directory traversal for scanning available commands, using `entry.path().is_file()` triggers expensive `stat` system calls that degrade performance significantly, and appending strings to a `HashSet` is slower than appending to a `Vec` followed by sorting and deduplicating.
**Action:** Always use `entry.file_type()` to check for files to avoid blocking `stat` calls (only falling back to `entry.path().is_file()` for symlinks), and prefer `Vec` with `sort_unstable()` and `dedup()` over `HashSet` for collecting and deduplicating large sets of strings.

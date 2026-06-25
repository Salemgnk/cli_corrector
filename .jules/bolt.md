## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-24 - Faster $PATH Traversal and Deduplication
**Learning:** Checking `entry.path().is_file()` triggers expensive blocking `stat` system calls for every file in the directory. Additionally, deduplicating large sets of strings by inserting them into a `HashSet` is slower than appending them to a `Vec` and using `sort_unstable()` followed by `dedup()`.
**Action:** When performing directory traversal, always use `entry.file_type()` and `entry.file_name()`. Fallback to `entry.path().is_file()` only for symlinks. For collecting and deduplicating large sets of strings, append to a `Vec` and use `sort_unstable()` + `dedup()` instead of `HashSet`.

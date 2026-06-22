## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-17 - Optimizing File System Traversal and Deduplication
**Learning:** When scanning large directories like $PATH, using `entry.path().is_file()` triggers expensive blocking `stat` system calls. Additionally, inserting into a `HashSet` is slower than appending to a `Vec` and sorting/deduplicating.
**Action:** Always use `entry.file_type()` and `entry.file_name()` to avoid `stat` calls and `PathBuf` allocations. When collecting and deduplicating large sets of strings, append to a `Vec` and use `sort_unstable()` followed by `dedup()` instead of `HashSet`.

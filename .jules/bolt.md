## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-24 - Optimize Directory Traversal and Collection
**Learning:** Using `entry.path().is_file()` and `entry.path().file_name()` triggers expensive `stat` calls and `PathBuf` allocations. Inserting into a `HashSet` is slower than pushing to a `Vec` and sorting/deduplicating.
**Action:** Use `entry.file_type()` and `entry.file_name()` to check if an entry is a file, falling back to `entry.path().is_file()` only for symlinks. For collecting unique strings, use `Vec::push` followed by `sort_unstable` and `dedup`.

## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2025-02-18 - Optimized directory traversal in load_available_commands
**Learning:** Using `entry.path().is_file()` during directory traversal triggers a blocking `stat` system call for every file, creating significant overhead when scanning `$PATH`. Furthermore, allocating into a `HashSet` adds unnecessary hashing overhead compared to a `Vec` with `sort_unstable` and `dedup`.
**Action:** Always prefer `entry.file_type()` which caches file metadata from `readdir`, avoiding `stat` calls except for symlinks. Use `Vec` sorting for deduplication of large string sets.

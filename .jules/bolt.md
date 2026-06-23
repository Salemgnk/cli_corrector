## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-18 - Optimizing directory traversal and large string collection deduplication
**Learning:** Checking `entry.path().is_file()` during directory traversal allocates a `PathBuf` and triggers a blocking `stat` system call. Using `entry.file_type()` avoids this. Furthermore, for large collections of strings, appending to a `Vec` and sorting/deduplicating at the end is significantly faster than inserting into a `HashSet`.
**Action:** When scanning directories (e.g., $PATH), always prefer `entry.file_type()` and `entry.file_name()`. Use `Vec` sorting+dedup instead of `HashSet` for collecting large numbers of deduplicated items.

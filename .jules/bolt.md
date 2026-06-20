## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2025-02-23 - Optimizing Directory Traversal and Deduplication
**Learning:** When scanning large directories (like `$PATH` commands), using `entry.path().is_file()` triggers expensive blocking `stat`/`lstat` system calls. Using `entry.file_type()` avoids this overhead. Additionally, collecting strings into a `Vec` and using `sort_unstable()` followed by `dedup()` is significantly faster than inserting them into a `HashSet`.
**Action:** Use `entry.file_type()` for directory traversal and favor `Vec` sorting and deduplication over `HashSet` for collecting large sets of strings.

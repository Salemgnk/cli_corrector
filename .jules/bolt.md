## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-30 - Optimizing Directory Traversal and Deduplication
**Learning:** When scanning $PATH, using `entry.path().is_file()` triggers expensive blocking `stat` system calls. Using `entry.file_type()` avoids this. Furthermore, appending strings to a `Vec` followed by `sort_unstable()` and `dedup()` is significantly faster than inserting into a `HashSet` for deduplication.
**Action:** Use `entry.file_type()` instead of `entry.path().is_file()` during directory traversal (except for symlinks), and prefer `Vec` with sorting over `HashSet` for deduplicating string collections in performance-critical paths.

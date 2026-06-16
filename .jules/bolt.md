## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-16 - Optimizing Directory Traversal and Deduplication
**Learning:** Checking `entry.path().is_file()` during directory traversal triggers expensive `stat` system calls. Using `entry.file_type()` is much faster, falling back to `path().is_file()` only for symlinks. Additionally, appending to a `Vec` and calling `sort_unstable()` + `dedup()` is significantly faster than using a `HashSet` for deduplicating large collections of strings.
**Action:** When scanning directories, prefer `entry.file_type()` over `entry.path().is_file()`. For deduplicating large string lists, benchmark `Vec::sort_unstable() + dedup()` against `HashSet` to avoid hashing overhead.

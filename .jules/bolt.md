## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-21 - Optimizing $PATH Command Scanning
**Learning:** When traversing directories and deduplicating large sets of string names (like scanning `$PATH`), using `entry.file_type()` avoids expensive `stat` calls compared to `entry.path().is_file()`. Furthermore, appending string names to a `Vec` and using `sort_unstable()` + `dedup()` is significantly faster than using a `HashSet`.
**Action:** Use `file_type()` for directory traversal when full metadata isn't needed, and prefer `Vec` with sorting for bulk string deduplication over `HashSet`.

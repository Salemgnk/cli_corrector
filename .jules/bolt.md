## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-07-01 - Optimize Directory Traversal and Deduplication
**Learning:** When scanning large directories like $PATH, using `entry.path().is_file()` causes redundant `stat` system calls. Using `entry.file_type()` avoids this. Additionally, appending to a `Vec` and using `sort_unstable()` followed by `dedup()` is measurably faster than inserting into a `std::collections::HashSet` for deduplicating strings.
**Action:** Use `entry.file_type()` for directory traversal and prefer `Vec` sorting for large string deduplication.

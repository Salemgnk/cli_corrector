## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-20 - Optimizing Directory Traversal
**Learning:** In the CLI fuzzy matcher (`load_available_commands`), using `entry.path().is_file()` triggers expensive `stat` system calls. Using `entry.file_type()` avoids this overhead. Additionally, collecting into a `Vec` and using `sort_unstable()` + `dedup()` is measurably faster (~6x) than collecting into a `HashSet` for deduplication.
**Action:** Always use `entry.file_type()` for directory traversal when possible, and prefer `Vec` sorting/deduplication over `HashSet` for large collections of strings.

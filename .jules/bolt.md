## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-17 - Avoiding Stat Calls in Directory Traversal
**Learning:** Using `entry.path().is_file()` during directory traversal triggers expensive blocking `stat`/`lstat` system calls. Additionally, collecting unique string elements into a `HashSet` is much slower than appending to a `Vec` and calling `sort_unstable()` followed by `dedup()`.
**Action:** When scanning directories like `$PATH`, use `entry.file_type()` and `entry.file_name()` instead of `path()` methods to leverage cached metadata and avoid allocations. Use `Vec` with sort/dedup instead of `HashSet` for bulk deduplication.

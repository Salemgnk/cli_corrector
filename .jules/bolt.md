## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-07-03 - Optimizing Directory Traversal and Collection
**Learning:** When scanning $PATH for executables, using `entry.path().is_file()` triggers expensive blocking `stat` system calls and `PathBuf` allocations. Using `entry.file_type()` and `entry.file_name()` is significantly faster. Furthermore, collecting large string sets into a `Vec` and calling `sort_unstable()` + `dedup()` is faster than inserting into a `HashSet`.
**Action:** Use `entry.file_type()` for directory traversal instead of `path().is_file()`, falling back to `path().is_file()` only for symlinks. Collect large sets into `Vec` and sort/dedup rather than using `HashSet`.

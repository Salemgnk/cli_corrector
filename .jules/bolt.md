## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-07-04 - Avoid stat calls and HashSet overhead in $PATH traversal
**Learning:** Using `entry.path().is_file()` during `$PATH` traversal triggers redundant blocking `stat` system calls and unnecessary `PathBuf` allocations. Also, inserting into a `HashSet` is slower than appending to a `Vec` followed by `sort_unstable()` and `dedup()`.
**Action:** Always use `entry.file_type()` (falling back to `entry.path().is_file()` only for symlinks) and `entry.file_name()` to check for files. Deduplicate large string collections using a `Vec` with sorting.

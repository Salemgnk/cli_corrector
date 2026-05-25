## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-25 - Avoid `entry.path().is_file()` during traversal
**Learning:** When scanning large directories (like parsing `$PATH`), using `entry.path().is_file()` creates a new `PathBuf` and triggers an expensive blocking `stat`/`lstat` system call for each entry.
**Action:** Use `entry.file_type()` and `entry.file_name()` instead. This utilizes the metadata already returned by `read_dir` on most platforms, avoiding redundant system calls and heap allocations. Only fallback to `entry.path().is_file()` for symlinks where following the link is necessary.

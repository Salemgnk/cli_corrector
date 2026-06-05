## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-05 - Avoid stat calls during directory traversal
**Learning:** Using `entry.path().is_file()` during directory traversal triggers an expensive, blocking `stat` system call and allocates a `PathBuf` for each entry. Using `entry.file_type()` often retrieves file metadata directly from the directory entry (`readdir`), significantly reducing latency when scanning large directories like `$PATH`.
**Action:** When performing directory traversals, always use `entry.file_type()` and `entry.file_name()` to filter entries, falling back to `entry.path().is_file()` only when dealing with symlinks.

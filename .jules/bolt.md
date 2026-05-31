## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-31 - Fast Path Iteration with File Types
**Learning:** Checking if a path is a file using `entry.path().is_file()` during $PATH traversal results in an unnecessary `stat` system call and `PathBuf` allocation per file. On most systems, file types are already fetched during directory iteration (via `dirent`).
**Action:** When scanning directories iteratively, always utilize `entry.file_type()` to check file types and skip building unnecessary PathBufs, as this avoids expensive blocking system calls.

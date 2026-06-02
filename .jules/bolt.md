## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-02 - Avoiding stat system calls in directory traversal
**Learning:** Checking for file executable permissions or whether an entry is a file using `entry.path().is_file()` triggers expensive blocking `stat` system calls and unnecessary `PathBuf` allocations.
**Action:** When performing directory traversal (like scanning the $PATH environment variable), use `entry.file_type()` and `entry.file_name()` instead of `entry.path().is_file()` and `entry.path().file_name()`. This retrieves the file type information directly from the directory entry on supported systems, significantly improving performance.

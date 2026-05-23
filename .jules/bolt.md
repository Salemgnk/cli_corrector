## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-17 - Avoid `stat` in Directory Traversal
**Learning:** Checking for file executable status or simply using `entry.path().is_file()` during directory traversal triggers expensive, blocking `stat`/`lstat` system calls. Using `entry.file_type()` directly avoids this overhead by retrieving the file type from the directory entry itself where possible.
**Action:** When scanning directories (like evaluating `$PATH`), always prioritize `entry.file_type()` over `entry.path().is_file()`. Use the path-based check only as a fallback for symlinks to maintain high performance.

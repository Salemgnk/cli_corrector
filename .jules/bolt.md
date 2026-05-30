## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-17 - Fast Directory Traversal
**Learning:** Using `entry.path().is_file()` inside a `fs::read_dir` loop triggers expensive `stat` system calls because it requires creating a full `PathBuf` and inspecting the file on disk. The directory entry often already has this information.
**Action:** Always use `entry.file_type()` and `entry.file_name()` instead of `.path()` methods during directory traversal. This performs O(1) checks using already loaded directory data instead of initiating new O(N) system calls. Fallback to `.path().is_file()` only for resolving symlinks.

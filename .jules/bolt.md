## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-05-24 - Avoiding Excessive stat Calls During Directory Traversal
**Learning:** When scanning large directories like those in the `$PATH` environment variable, using `entry.path().is_file()` inside an `fs::read_dir` loop is a major performance bottleneck. It triggers an expensive, blocking `stat` system call for every single entry.
**Action:** Always use `entry.file_type()` and `entry.file_name()` instead. This utilizes the metadata already provided by the `readdir` system call (on supported OSes), saving significant I/O latency and unnecessary `PathBuf` allocations. Fall back to `entry.path().is_file()` only when handling symlinks (`file_type.is_symlink()`).

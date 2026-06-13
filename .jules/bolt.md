## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-13 - Fast Directory Traversal in $PATH
**Learning:** `entry.path().is_file()` in `load_available_commands` causes slow `stat` syscalls and allocates `PathBuf` for every directory entry, heavily slowing down $PATH traversal. Using `entry.file_type()` and `entry.file_name()` is ~45% faster because it reads metadata directly from the directory entry on most platforms.
**Action:** When scanning directories, always use `entry.file_type()` and `entry.file_name()`. Only fallback to `entry.path().is_file()` when `entry.file_type()` indicates a symlink. Avoid `metadata()` or `PermissionsExt` unless strictly necessary.

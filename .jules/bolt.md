## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-17 - Optimizing Directory Traversals and Deduplication
**Learning:** When scanning $PATH commands, using a HashSet and entry.path().is_file() causes significant performance issues due to expensive hashing, memory allocations (PathBuf), and blocking stat system calls.
**Action:** Always use entry.file_type() over entry.path().is_file() to avoid stat calls when possible, and use a Vec with sort_unstable() and dedup() instead of HashSet for faster deduplication of large string sets.

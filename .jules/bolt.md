## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.
## 2026-07-05 - Avoid stat calls and HashSet for bulk loading
**Learning:** Iterating over PATH directories involves many files. Constructing PathBuf and calling is_file invokes stat, adding I/O overhead. Also, HashSet insertion is slower than pushing to a Vec and sorting for bulk deduplication.
**Action:** Always use entry.file_type and collect into a Vec followed by sort_unstable and dedup when reading directories in bulk.

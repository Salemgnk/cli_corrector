## 2024-05-16 - Delaying Expensive Distance Calculations
**Learning:** In the CLI fuzzy matcher (`suggest_command_local`), calculating the Levenshtein distance before performing a simple length difference check introduces unnecessary latency. `levenshtein` has a time complexity of O(M*N), whereas checking string length difference is O(1).
**Action:** Always perform cheap filtering operations (like length or boundary checks) before invoking computationally expensive algorithms on large datasets.

## 2024-06-29 - Optimize Command Discovery Collection
**Learning:** When collecting and deduplicating large sets of strings like `$PATH` executable names, appending to a `Vec` and using `sort_unstable()` followed by `dedup()` is significantly faster (~45% reduction in execution time) compared to inserting into a `HashSet`. Additionally, using `entry.file_type()` instead of `entry.path().is_file()` avoids expensive blocking `stat` system calls during directory traversal.
**Action:** Always prefer `Vec` with `sort_unstable` and `dedup` over `HashSet` for large batch collection scenarios where lookup frequency is lower than insertion frequency, and leverage metadata pre-fetched by `readdir` (like `entry.file_type()`) to avoid redundant system calls.

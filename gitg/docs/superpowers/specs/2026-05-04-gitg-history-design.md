# Design Spec: gitg history

**Date:** 2026-05-04
**Topic:** Timeline Visualization

## Overview
The `history` command allows users to view a chronological log of commits by traversing the parent pointers in the object graph.

## Requirements
- Start traversal from the current `HEAD`.
- Display commits in reverse chronological order (newest first).
- Support a concise one-line output format by default.
- Support a `-n` or `--limit` flag to restrict the number of commits shown.
- Gracefully handle repositories with no commits.

## User Interface
- **Command:** `gitg history [-n <count>]`
- **Output Format:** `[short-hash] [first-line-of-message]`
- **Example Output:**
  ```
  f2d0d3d feat: implement commit command
  85aeafe feat: implement add command
  ```

## Architecture & Data Flow
1. **HEAD Resolution:** Use `Repository::get_head_hash()` to find the starting commit.
2. **Graph Traversal:**
   - Initialize `count = 0`.
   - While `current_hash` is present AND `count < limit`:
     - Read commit object from `.rvcs/objects/[hash]`.
     - Parse the content to extract the `parent` hash and the `message`.
     - Print the short hash (first 7 chars) and the first line of the message.
     - `current_hash = parent_hash`.
     - `count++`.

## Testing Strategy
- **Unit Tests:** Parsing logic for commit objects (extracting parent and message).
- **Integration Tests:**
  - Verify output for a single commit.
  - Verify output for multiple commits (correct order).
  - Verify the `-n` limit works correctly.
  - Verify behavior in an empty repository.

## Success Criteria
- [ ] History is traversed correctly via parent pointers.
- [ ] Output matches the concise one-line format.
- [ ] The `-n` flag correctly limits output.
- [ ] Commits are shown in newest-to-oldest order.

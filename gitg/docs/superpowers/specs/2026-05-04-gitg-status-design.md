# Design Spec: gitg status

**Date:** 2026-05-04
**Topic:** Differential Analysis

## Overview
The `status` command provides a comprehensive report of the repository's current state by comparing the Working Directory, the Staging Index, and the Last Commit (HEAD).

## Requirements
- **Three-Way Comparison:** Identify staged changes, unstaged changes, and untracked files.
- **Metadata Cache:** Store file `size` and `mtime` in the Index to avoid unnecessary re-hashing of unchanged files in the working directory.
- **Visual Feedback:** Use color-coded output (Green for staged, Red/Yellow for unstaged/untracked).
- **Graceful Empty State:** Handle repositories with no commits or empty directories correctly.

## User Interface
- **Command:** `gitg status`
- **Output Categories:**
  - `Changes to be committed:` (Staged)
  - `Changes not staged for commit:` (Unstaged)
  - `Untracked files:` (Untracked)

## Data Structures

### Updated Index Format (`.rvcs/index`)
Plain text, one entry per line:
`[hash] [size] [mtime] [path]`

- `hash`: BLAKE3 hash of content.
- `size`: File size in bytes.
- `mtime`: Last modified time (Unix timestamp).
- `path`: Relative path from repo root.

## Architecture & Data Flow

### 1. Data Collection
- **HEAD:** Resolve `HEAD` -> current commit -> root tree. Create a map of `path -> hash`.
- **Index:** Read `.rvcs/index`. Create a map of `path -> (hash, size, mtime)`.
- **Working Directory:** Recursively scan the directory (skipping `.rvcs` and potentially `.git`). Create a map of `path -> (size, mtime)`.

### 2. Comparison Logic
Iterate over the union of all paths found:
- **Staged:** `index[path].hash != HEAD[path].hash`.
- **Unstaged:**
  - If `index[path]` exists:
    - If `working[path].size != index[path].size` OR `working[path].mtime != index[path].mtime`:
      - Re-hash `working[path]`.
      - If `new_hash != index[path].hash` -> **Modified**.
- **Untracked:** `path` exists in `working` but not in `index`.

### 3. Display
Print results grouped by category. If no changes exist, print "nothing to commit, working tree clean".

## Testing Strategy
- **Unit Tests:** Index parsing with metadata, path comparison logic.
- **Integration Tests:**
  - Verify detection of new/modified/deleted files in each category.
  - Verify metadata cache correctly avoids re-hashing.
  - Verify output formatting and colors.

## Success Criteria
- [ ] Status correctly identifies all three categories of changes.
- [ ] Index includes and utilizes metadata cache (size/mtime).
- [ ] Output is human-readable and accurately reflects the repo state.

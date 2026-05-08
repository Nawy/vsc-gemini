# Design Spec: gitg revert

**Date:** 2026-05-04
**Topic:** State Restoration

## Overview
The `revert` command allows users to restore the repository to a previous state. It supports two modes:
1. **Rollback:** Move the repository state (HEAD, Index, and Working Directory) to a specific commit ID.
2. **Discard:** Revert the Working Directory and Index to match the current HEAD, effectively discarding all uncommitted changes.

## Requirements
- **Atomic Operations:** The revert must either succeed completely or fail without leaving the repository in a broken state.
- **Untracked Files:** Untracked files in the working directory must be preserved.
- **Metadata Sync:** The Index must be updated with the target state's hashes, sizes, and mtimes.
- **Error Handling:** Provide clear errors if the commit ID is invalid.

## User Interface
- **Command:** `gitg revert [commit_id]`
- **Modes:**
  - `gitg revert`: Discards local changes (resets to HEAD).
  - `gitg revert <id>`: Rolls back the entire project to the specified commit.

## Architecture & Data Flow

### 1. Target Resolution
- If `commit_id` is provided:
  - Verify the object exists and is a `commit`.
  - Resolve to its root `tree`.
- If no ID:
  - Resolve `HEAD` -> current commit -> root `tree`.
  - If no `HEAD` exists (empty repo), abort with error.

### 2. Synchronization (Atomic Phase)
- **Index Update:** Load the target tree and populate the Index.
- **Working Directory Sync:**
  - **Add/Update:** For every entry in the target tree, write the blob content to the working directory.
  - **Delete:** For every file currently in the Index (or tracked state) that is NOT in the target tree, delete it from the working directory.
  - **Preserve:** Do not touch files that are untracked (present in working dir but not in the current index).

### 3. Finalization
- If a `commit_id` was provided, update the current branch ref (or `HEAD`) to this ID.
- Update the Index with the new `size` and `mtime` metadata from the freshly written files.

## Testing Strategy
- **Integration Tests:**
  - `revert` (discard) modified files.
  - `revert` (discard) deleted files.
  - `revert <id>` to an older state and verify file contents.
  - Verify that untracked files are not deleted.
  - Verify atomicity by simulating a write failure (if possible).

## Success Criteria
- [ ] Local changes are discarded correctly when no ID is provided.
- [ ] Repository rolls back to a specific ID correctly.
- [ ] Untracked files are preserved.
- [ ] Operation is atomic and robust.

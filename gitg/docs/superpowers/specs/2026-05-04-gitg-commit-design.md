# Design Spec: gitg add & commit

**Date:** 2026-05-04
**Topic:** Staging and Snapshotting

## Overview
Implementation of the staging area (`add`) and snapshot creation (`commit`) using a content-addressable storage model.

## Requirements
- **Hashing:** Use BLAKE3 for all content and object identifiers.
- **Staging:** Maintain a simple text-based index at `.rvcs/index`.
- **Deduplication:** Store unique file contents (blobs) once in `.rvcs/objects/`.
- **Object Model:**
  - **Blob:** Raw file content.
  - **Tree:** List of entries (name, hash, type).
  - **Commit:** Points to a tree, parent commit, and includes metadata (message, timestamp).

## User Interface
- `gitg add <file>`: Stages a file.
- `gitg commit -m "<message>"`: Creates a snapshot of staged changes.

## Data Structures

### Index Format (`.rvcs/index`)
Plain text, one entry per line:
`[hash] [path]`

### Object Storage
Stored in `.rvcs/objects/[hash]` (optional: use first 2 chars of hash as subdirectory).

### Object Types
- **Blob:** Just the data.
- **Tree:** 
  ```
  blob [hash] [filename]
  tree [hash] [dirname]
  ```
- **Commit:**
  ```
  tree [hash]
  parent [hash] (optional)
  author [name]
  date [timestamp]

  [message]
  ```

## Architecture & Data Flow

### `gitg add <path>`
1. Validate path exists.
2. Read file content.
3. Compute BLAKE3 hash.
4. Write content to `.rvcs/objects/[hash]`.
5. Update or append entry in `.rvcs/index`.

### `gitg commit -m "<message>"`
1. Read `.rvcs/index`.
2. Generate Tree object(s) from index entries.
3. Generate Commit object pointing to the root Tree and current parent (from `HEAD`).
4. Write Tree and Commit objects to `.rvcs/objects/`.
5. Update `.rvcs/refs/heads/main` (or current branch) to the new commit hash.
6. Clear/Update `.rvcs/index` (or mark as committed).

## Testing Strategy
- **Unit Tests:** Hashing logic, index parsing, object serialization.
- **Integration Tests:** 
  - `add` a file and verify it's in the index and objects.
  - `commit` and verify the object graph is traversable.
  - Verify deduplication by adding the same content twice.

## Success Criteria
- [ ] BLAKE3 hashing is used.
- [ ] `gitg add` populates the index.
- [ ] `gitg commit` creates a valid commit/tree/blob graph.
- [ ] Identical files share the same blob object.

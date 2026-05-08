# Intro
Building a version control system (VCS) from scratch is a rite of passage for any Rust developer looking to master systems programming. To make this project successful, you need to balance low-level performance with high-level usability.

# Core Objective
Develop a standalone, high-performance Version Control System (VCS) using Rust. This system must operate independently of Git or any other third-party versioning binaries. The focus is on building a content-addressable storage system that is memory-efficient and blazing fast. VCS must track text and binary files.

# Required Command Suite
Your CLI must implement the following five core commands with intuitive syntax and clear output:

- init - Initialize Repository,	Creates the necessary metadata structures (e.g., a .rvcs directory) to track changes in the current directory.
- commit - Snapshot Changes,	Captures the current state of tracked files, saves the data to the internal database, and creates a unique identifier for the snapshot.
- history - View Timeline,	Displays a chronological log of all commits, including commit IDs, timestamps, and messages.
- revert - Restore State,	Two modes: (1) Roll back the entire project to a specific commit ID, or (2) Discard all current local changes to match the last commit.
- status - Differential Analysis,	Compares the current working directory against the last commit and reports added, modified, or deleted files.

# Technical Performance Requirements
## Fast Change Detection
The application must not rely on slow, recursive file scanning. You should implement a mechanism (like hashing or tracking file metadata) to identify modified files instantly.
## Memory-Efficient Storage
Avoid redundant data storage. If a 10MB file hasn't changed between commits, the system should not save it twice.
- Deduplication: Use pointers or references to existing data blocks.
- Compression: Utilize crates like flate2 or zstd to minimize the disk footprint of your snapshot history.

## Robust Reversion Logic
The revert command must be atomic. If a restoration fails halfway through, the repository should not be left in a "broken" state. It should either succeed completely or roll back the attempt.

# User Experience (UX) & Documentation
- Self-Documenting CLI: Every command must support a --help flag providing clear examples of usage
- Error Handling: Provide "human-friendly" error messages. Instead of a Rust panic, tell the user why a command failed (e.g., "Error: Cannot revert to a non-existent commit ID").
- Visual Feedback: Use terminal styling (via crates like colored or clap) to make status and history easy to read at a glance.

*The "Golden Rule"*: If a user knows how to use Git, they should feel at home. If they’ve never used version control, they should still be able to figure it out in five minutes.
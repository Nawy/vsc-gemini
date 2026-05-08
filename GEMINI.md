# gitg: A Rust-based Version Control System

`gitg` is a standalone, high-performance Version Control System (VCS) implemented in Rust. It focuses on being a content-addressable storage system that is memory-efficient and blazing fast, operating independently of Git.

## Project Purpose

The core objective is to develop a VCS that tracks both text and binary files using a mechanism like hashing for instant change detection and deduplication for efficient storage.

## Core Technologies

- **Language:** Rust (Edition 2024)
- **Metadata Directory:** `.rvcs` (Planned)
- **Target Features:** Content-addressable storage, deduplication, compression.

## Command Suite (Planned)

The CLI is intended to support the following core commands:

- `init`: Creates necessary metadata structures (`.rvcs`).
- `commit`: Captures snapshots of tracked files with unique identifiers.
- `history`: Displays a chronological log of commits.
- `revert`: Restores the project state to a specific commit or discards local changes.
- `status`: Compares the working directory against the last commit.

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (Edition 2024)

### Building and Running

To build the project:
```bash
cd gitg
cargo build
```

To run the application:
```bash
cd gitg
cargo run
```

To run tests:
```bash
cd gitg
cargo test
```

## Development Conventions

- **Atomic Operations:** Ensure the `revert` command and other state-modifying operations are atomic.
- **Error Handling:** Provide human-friendly error messages instead of panicking.
- **Performance:** Prioritize hashing and metadata tracking over recursive file scanning.
- **Storage:** Use pointers or references for deduplication and compression (e.g., `flate2`, `zstd`) for snapshot history.
- **UX:** Follow Git-like conventions while maintaining simplicity for new users.

## Project Structure

- `gitg/`: Root of the Rust package.
  - `src/main.rs`: Entry point for the CLI.
  - `Cargo.toml`: Package configuration and dependencies.
- `DESIGN.md`: Original design specification and requirements.

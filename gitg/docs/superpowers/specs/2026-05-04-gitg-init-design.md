# Design Spec: gitg init

**Date:** 2026-05-04
**Topic:** Repository Initialization

## Overview
The `init` command is the entry point for using `gitg`. It sets up the necessary metadata structures to track a project.

## Requirements
- Create a `.rvcs` directory in the current working directory.
- Create an `objects/` subdirectory inside `.rvcs/`.
- Create a `HEAD` file inside `.rvcs/`.
- Handle existing repositories gracefully (idempotency).

## User Interface
- **Command:** `gitg init`
- **Success Message:** `Initialized empty gitg repository in [absolute path]/.rvcs/`
- **Existing Message:** `gitg repository already exists in [absolute path]/.rvcs/`

## Architecture & Data Flow
1. **Directory Detection:** The application checks for the existence of `.rvcs`.
2. **Idempotency Check:** If `.rvcs` exists, the process exits with a success message and code 0.
3. **Structure Creation:**
   - `std::fs::create_dir_all(".rvcs/objects")` ensures both the root and objects directory exist.
4. **Metadata Initialization:**
   - Write `ref: refs/heads/main\n` to `.rvcs/HEAD`.

## Testing Strategy
- **Unit Tests:** Verify that the directory structure is created correctly in a temporary directory.
- **Integration Tests:** Run the CLI command and inspect the filesystem.
- **Idempotency Test:** Run `init` twice and ensure the second run succeeds without error or modification.

## Success Criteria
- [ ] `.rvcs/` exists.
- [ ] `.rvcs/objects/` exists.
- [ ] `.rvcs/HEAD` contains the correct ref.
- [ ] Command is idempotent.

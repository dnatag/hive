# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**The Hive** is a terminal-based (TUI) parallel orchestration engine for AI-powered coding missions. It supervises multiple AI agents executing atomic coding tasks simultaneously using Git worktrees for isolation.

## Build Commands

```bash
# Build release binary
cargo build --release

# Run the hive CLI
./target/release/hive
```

## Architecture

### Actor Model Design

```
┌─────────────┐    Events    ┌──────────────┐    Commands    ┌─────────────┐
│     TUI     │◄────────────►│  Supervisor  │◄──────────────►│   Workers   │
│  (Render)   │              │   (Brain)    │                │  (Agents)   │
└─────────────┘              └──────────────┘                └─────────────┘
```

- **TUI** (`src/tui/`): Pure rendering layer using ratatui, handles user input
- **Supervisor** (`src/supervisor.rs`): Async Tokio task managing state and mission queue
- **Workers** (`src/worker.rs`): Independent async tasks executing missions in git worktrees

### Source Structure

```
src/
├── main.rs           # Entry point, TUI initialization
├── supervisor.rs     # Mission queue and worker lifecycle management
├── worker.rs         # Individual mission execution in isolation
├── git_ops.rs        # Git worktree operations for mission isolation
└── tui/
    ├── mod.rs        # TUI module
    ├── events.rs     # Event handling
    └── layout.rs     # UI rendering
```

## Mission Lifecycle

```
QUEUED → PROVISIONING → PLANNING → APPLYING → REVIEW_NEEDED → COMPLETING → DONE
```

States defined in AGENTS.md:
- `Queued`: Waiting for free slot
- `Provisioning`: Creating git worktree
- `Planning`: Running `/m.plan`
- `Applying`: Running `/m.apply`
- `ReviewNeeded`: AI finished, waiting for human
- `UnderReview`: Human inspecting (via shell context switch)
- `Completing`: Running `/m.complete`
- `Done`: Completed and cleaned up

## Git Worktree Isolation

Each mission runs in `.hive/runners/{mission-id}/` as an isolated git worktree. The worktree inherits project setup including `.mission/` directory. Cleanup removes worktree on completion.

## Dependencies

- **ratatui**: Terminal UI rendering
- **crossterm**: Terminal input handling
- **tokio**: Async runtime
- **clap**: CLI argument parsing
- **anyhow**: Error handling

## Key Principles (from governance.md)

1. **Track Complexity**: Match architecture to mission scope (1-4 tracks)
2. **Focused Scope**: Only modify files in mission SCOPE
3. **Rule of Three**: WET before DRY (duplicate twice, abstract on third)
4. **Mandatory Verification**: Every mission requires executable verification

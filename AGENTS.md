# 🤖 Agent Architecture Guide

## Architecture

```
TUI ◄──► Supervisor ◄──► Workers
(Render)   (Brain)       (Agents)
```

**Components:**
- **TUI**: Pure rendering, user input via ratatui
- **Supervisor**: Manages queue, spawns workers, handles events
- **Workers**: Execute missions in isolated git worktrees

## Mission Lifecycle

```
Queued → Provisioning → Planning → Applying → ReviewNeeded → Completing → Done
```

**Status Enum:**
```rust
pub enum MissionStatus {
    Queued, Provisioning, Planning, Applying,
    ReviewNeeded, UnderReview, Completing, Done, Failed(String),
}
```

## Worker Flow

1. **Provision**: Create `.hive/runners/{id}` git worktree
2. **Plan**: Run `m.plan "intent"` in worktree
3. **Apply**: Run `m.apply` to execute
4. **Review**: Wait for human approval
5. **Complete**: Run `m.complete`, archive, cleanup

## Git Worktree Isolation

Each mission runs in `.hive/runners/{mission-id}/` - isolated branch, inherits `.mission/`.

## Idiomatic Rust Patterns

### Error Handling (thiserror)
```rust
#[derive(Debug, Error)]
pub enum WorkerError {
    #[error("Worktree creation failed: {0}")]
    WorktreeCreationFailed(String),
}
```

### Trait-Based DI (for testing)
```rust
#[async_trait::async_trait]
trait CommandExecutor: Send + Sync {
    async fn execute(&self, cmd: &str, cwd: &Path) -> Result<CommandOutput>;
}
```

### Shared State (Arc)
```rust
pub struct Worker {
    config: Arc<WorkerConfig>,
    event_tx: broadcast::Sender<WorkerEvent>,
}
```

## Slash Commands

```bash
m.plan              # Create mission.md from intent in mission.md
m.clarify           # Refine vague intent (reads from mission.md)
m.apply             # Execute mission
m.complete          # Archive & update metrics
```

**Workflow:**
- `/m.plan` → Requires clear intent in `mission.md`
- `/m.clarify` → Refines vague intent, updates `mission.md` with questions
- `/m.apply` → Executes planned mission
- `/m.complete` → Archives and updates metrics

## File Structure

```
src/
├── main.rs           # Entry, TUI init
├── supervisor.rs     # Queue, event handling
├── worker.rs         # Actor, worktree ops
└── tui/              # Rendering
```

## TDD Practice

1. **RED**: Write failing test first
2. **GREEN**: Minimal code to pass
3. **REFACTOR**: Improve keeping tests green

**Track 2+ requires:**
- `cargo test` passes
- Test with mocks for external deps (Git, commands)

## Idiomatic Rust

| Pattern | Usage |
|---------|-------|
| `thiserror` | Define error types with `#[error]`
| `?` operator | Early return on errors
| `Arc<T>` | Share across async tasks
| `tokio::sync` | broadcast/mpsc for actor comms
| `#[async_trait]` | Trait methods for DI/mocks

## See Also

- `.mission/governance.md` - Workflow rules
- `.mission/metrics.md` - Performance data
- `CLAUDE.md` - Build/test commands

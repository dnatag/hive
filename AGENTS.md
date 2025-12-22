# 🤖 Agent Architecture Guide

This document explains how The Hive orchestrates AI agents and manages mission execution.

## 🏗️ Architecture Overview

The Hive uses an **Actor Model** to coordinate between the UI and agent execution:

```
┌─────────────┐    Events    ┌──────────────┐    Commands    ┌─────────────┐
│     TUI     │◄────────────►│  Supervisor  │◄──────────────►│   Workers   │
│  (Render)   │              │   (Brain)    │                │  (Agents)   │
└─────────────┘              └──────────────┘                └─────────────┘
```

### Components

- **TUI**: Pure rendering layer, handles user input
- **Supervisor**: Manages mission queue and worker lifecycle  
- **Workers**: Execute individual missions in isolation

## 🎯 Mission System

### Mission Definition

Missions are defined by intent strings that get processed by the mission toolkit:

```bash
# Example mission intents
"Fix the authentication issue in the login component"
"Add error handling to the payment processing module"
"Refactor the user service for better performance"
```

The mission toolkit converts these intents into structured missions in `.mission/mission.md`:

```markdown
# Mission: Fix Login Authentication Bug

## INTENT
Fix the authentication issue in the login component where users with special characters in passwords cannot log in.

## SCOPE
- src/auth/login.rs
- tests/auth_test.rs

## PLAN
1. Analyze password validation logic
2. Update regex patterns to handle special characters
3. Add comprehensive test cases
4. Verify all existing tests pass

## VERIFICATION
- [ ] Users can log in with special characters
- [ ] All existing tests pass
- [ ] New test coverage added
```

### Mission Lifecycle

```rust
#[derive(Debug, Clone)]
pub enum MissionStatus {
    Queued,           // Waiting for worker slot
    Provisioning,     // Creating git worktree
    Planning,         // Running /m.plan
    Applying,         // Running /m.apply
    ReviewNeeded,     // Ready for human review
    UnderReview,      // Human inspecting
    Completing,       // Running /m.complete
    Done,             // Completed successfully
    Failed(String),   // Failed with error
}
```

## 🔧 Worker Implementation

### Worker Lifecycle

Each worker follows this sequence:

1. **Provision**: Create isolated git worktree
2. **Reset**: Clear existing `.mission/mission.md` to start fresh
3. **Plan**: Run `/m.plan "intent"` to create structured mission
4. **Execute**: Run `/m.apply` to implement the mission
5. **Monitor**: Stream logs to supervisor
6. **Review Gate**: Wait for human approval
7. **Complete**: Run `/m.complete` for archival and metrics
8. **Cleanup**: Remove worktree

### Code Structure

```rust
pub struct Worker {
    id: MissionId,
    worktree_path: PathBuf,
    mission: Mission,
    status_tx: mpsc::Sender<WorkerEvent>,
}

impl Worker {
    pub async fn run(&mut self) -> Result<()> {
        self.provision_worktree().await?;
        self.reset_mission_state().await?;
        self.plan_mission().await?;
        self.execute_mission().await?;
        self.wait_for_review().await?;
        self.complete_mission().await?;
        self.cleanup().await?;
        Ok(())
    }
}
```

## 🌳 Git Worktree Management

### Isolation Strategy

Each mission gets its own worktree:

```bash
# Main repository
project/
├── src/
├── .git/
└── .hive/
    └── runners/
        ├── mission-001/  # Worktree for mission 1
        ├── mission-002/  # Worktree for mission 2
        └── mission-003/  # Worktree for mission 3
```

### Worktree Operations

```rust
pub struct GitOps;

impl GitOps {
    pub async fn create_worktree(mission_id: &str) -> Result<PathBuf> {
        let branch = format!("hive/mission-{}", mission_id);
        let path = format!(".hive/runners/{}", mission_id);
        
        // Create worktree - inherits existing project setup
        Command::new("git")
            .args(["worktree", "add", "-b", &branch, &path])
            .output()
            .await?;
            
        Ok(PathBuf::from(path))
    }
    
    pub async fn reset_mission_state(worktree_path: &Path) -> Result<()> {
        let mission_file = worktree_path.join(".mission/mission.md");
        
        if mission_file.exists() {
            // Clear existing mission to start fresh
            tokio::fs::write(&mission_file, "").await?;
        }
        
        Ok(())
    }
    
    pub async fn cleanup_worktree(path: &Path) -> Result<()> {
        Command::new("git")
            .args(["worktree", "remove", path.to_str().unwrap()])
            .output()
            .await?;
            
        Ok(())
    }
}
```

## 🔄 Event System

### Event Types

```rust
#[derive(Debug, Clone)]
pub enum AppEvent {
    // User input
    KeyPress(KeyEvent),
    
    // Worker events
    MissionQueued(MissionId),
    MissionStarted(MissionId),
    MissionLog(MissionId, String),
    MissionStatusChanged(MissionId, MissionStatus),
    
    // System events
    WorkerSpawned(MissionId),
    WorkerFinished(MissionId, Result<()>),
    CleanupRequested,
}
```

### Event Flow

```rust
// Supervisor receives events and updates state
pub async fn handle_event(&mut self, event: AppEvent) {
    match event {
        AppEvent::MissionQueued(id) => {
            self.queue_mission(id).await;
        }
        AppEvent::MissionStatusChanged(id, status) => {
            self.update_mission_status(id, status).await;
        }
        // ... other events
    }
}
```

## 🔌 Mission Toolkit Integration

### Interface Contract

The Hive integrates with the Mission Toolkit (`m` binary) using these commands in each worktree:

```bash
# Plan a mission from intent (inherits project setup)
/m.plan "Your development intent here"

# Execute the planned mission
/m.apply

# Complete and archive the mission
/m.complete
```

### Prerequisites

Before using The Hive, your project must be initialized with mission-toolkit:

```bash
# One-time setup in main project
m init
```

Each worktree will inherit this setup without reinitializing.

### Mission Structure

Each worktree contains a `.mission/` directory:

```
.mission/
├── governance.md          # Core principles and workflow rules
├── backlog.md            # Future work and refactoring opportunities
├── metrics.md            # Aggregate performance statistics
├── mission.md            # Current active mission (auto-generated)
└── completed/            # Archived missions and detailed metrics
    ├── YYYY-MM-DD-HH-MM-mission.md
    └── YYYY-MM-DD-HH-MM-metrics.md
```

### Expected Output Format

The mission toolkit outputs structured logs that The Hive parses:

```
[PLAN] Analyzing intent: Fix login authentication bug
[PLAN] Identified scope: src/auth/login.rs, tests/auth_test.rs
[APPLY] Modifying src/auth/login.rs
[APPLY] Adding test cases to tests/auth_test.rs
[VERIFY] Running tests... PASSED
[COMPLETE] Mission archived with metrics
```

## 🛡️ Error Handling

### Recovery Strategies

1. **Worker Crashes**: Supervisor detects and cleans up worktree
2. **Git Conflicts**: Pause mission for human intervention
3. **Timeout**: Kill worker and mark mission as failed
4. **System Shutdown**: Cleanup all worktrees on exit

### Cleanup on Exit

```rust
pub async fn cleanup_all_worktrees() -> Result<()> {
    let runners_dir = Path::new(".hive/runners");
    if runners_dir.exists() {
        for entry in fs::read_dir(runners_dir)? {
            let path = entry?.path();
            GitOps::cleanup_worktree(&path).await?;
        }
    }
    Ok(())
}
```

## 🔧 Extending The Hive

### Adding New Mission Types

1. Define mission schema in `src/mission/types.rs`
2. Implement execution logic in `src/worker/executors/`
3. Add UI components in `src/tui/components/`
4. Register with supervisor in `src/supervisor.rs`

### Custom Agents

Integrate custom agents by implementing the mission toolkit workflow:

```rust
pub trait MissionExecutor {
    async fn plan(&self, intent: &str, worktree: &Path) -> Result<MissionPlan>;
    async fn apply(&self, worktree: &Path) -> Result<ExecutionResult>;
    async fn complete(&self, worktree: &Path) -> Result<CompletionResult>;
}
```

## 📊 Monitoring & Metrics

### Built-in Metrics

- Active missions count
- Success/failure rates  
- Average mission duration
- Resource usage (CPU, memory)
- Git worktree count

### Custom Metrics

Add custom metrics by implementing the `MetricsCollector` trait:

```rust
pub trait MetricsCollector {
    fn collect(&self) -> HashMap<String, f64>;
}
```

## 🧪 Testing Agents

### Unit Tests

```rust
#[tokio::test]
async fn test_worker_lifecycle() {
    let mut worker = Worker::new("test-mission");
    let result = worker.run().await;
    assert!(result.is_ok());
}
```

### Integration Tests

```rust
#[tokio::test]
async fn test_full_mission_flow() {
    let hive = Hive::new();
    hive.queue_mission("test-mission.md").await;
    // ... test complete flow
}
```

## 📚 References

- [Tokio Actor Pattern](https://tokio.rs/tokio/tutorial/channels)
- [Git Worktree Documentation](https://git-scm.com/docs/git-worktree)
- [Ratatui Examples](https://github.com/ratatui-org/ratatui/tree/main/examples)
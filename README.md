# 🐝 The Hive

> A parallel orchestration engine for AI-powered coding missions

The Hive is a terminal-based command center that allows developers to supervise multiple AI agents executing coding tasks simultaneously. 

Each agent works in isolation using Git worktrees, enabling safe parallel development with human oversight.

## ✨ Features

- **Parallel Execution**: Run multiple AI coding missions simultaneously
- **Safe Isolation**: Each mission runs in its own Git worktree
- **Live Monitoring**: Real-time dashboard showing mission status and logs
- **Human-in-the-Loop**: Inspect and intervene in any mission at any time
- **Review Gate**: Approve changes before they're merged to main branch

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+ 
- Git 2.25+ (for worktree support)
- Project initialized with `m init` (run once in your main project)

### Installation

```bash
git clone https://github.com/dnatag/hive
cd hive
cargo build --release
```

### Basic Usage

1. **Start The Hive**:
   ```bash
   ./target/release/hive
   ```

2. **Navigate the Dashboard**:
   - `↑/↓`: Navigate mission list
   - `Enter`: View mission details
   - `i`: Inspect mission (drop into shell)
   - `q`: Quit and cleanup

3. **Add Missions**:
   ```bash
   # Queue a new mission with intent
   ./target/release/hive add "Fix the login bug in auth module"
   ```

## 📋 Mission Lifecycle

```
QUEUED → PROVISIONING → PLANNING → APPLYING → REVIEW_NEEDED → COMPLETING → DONE
```

- **QUEUED**: Waiting for available slot
- **PROVISIONING**: Creating Git worktree
- **PLANNING**: AI planning the mission approach
- **APPLYING**: AI agent executing the mission
- **REVIEW_NEEDED**: Ready for human review
- **COMPLETING**: Finalizing and archiving mission
- **DONE**: Mission completed and cleaned up

## ⚙️ Configuration

Create `~/.hive/config.toml`:

```toml
[general]
max_concurrent_missions = 4
shell = "/bin/bash"
cleanup_on_exit = true

[git]
worktree_base = ".hive/runners"
branch_prefix = "hive/mission"

[ui]
refresh_rate_ms = 100
log_buffer_size = 1000
```

### Project Setup

Before using The Hive, ensure your project is initialized with mission-toolkit:

```bash
# One-time setup in your main project
cd your-project
m init --ai claude

# Now you can use The Hive
hive
```

## 🔍 Inspection Mode

The killer feature of The Hive is the ability to inspect any running mission:

1. Select a mission in the dashboard
2. Press `i` to enter inspection mode
3. You'll be dropped into a shell in the mission's worktree
4. Examine files, run tests, make manual changes
5. Type `exit` to return to the dashboard

## 🛠️ Troubleshooting

### Common Issues

**Git worktree errors**:
```bash
# Clean up stale worktrees
git worktree prune
```

**Permission errors**:
```bash
# Ensure proper permissions
chmod +x target/release/hive
```

**Mission toolkit not found**:
```bash
# Verify mission toolkit is in PATH
which m
m version
```

### Logs

The Hive logs to `~/.hive/logs/hive.log`. Check this file for detailed error information.

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

MIT License - see [LICENSE](LICENSE) for details.

## 🔗 Related Projects

- [Mission Toolkit](https://github.com/dnatag/mission-toolkit) - The AI agent framework
- [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI library
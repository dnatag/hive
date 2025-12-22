Here is the comprehensive Product Requirements Document (PRD) and the Actionable Implementation Plan for **"The Hive"**.

This document serves as the "Source of Truth" for building the application.

---

# 🐝 Project Name: The Hive

**Tagline:** A parallel orchestration engine for `mission-toolkit`.

## 1. Executive Summary

**The Hive** is a terminal-based (TUI) command center built in **Rust**. It allows a single developer to supervise multiple AI agents executing atomic coding missions simultaneously. It solves the concurrency problem by creating ephemeral **Git Worktrees** for each mission, ensuring file isolation while enabling a "Review Gate" workflow where the human can inspect and intervene before code is merged.

---

## 2. High-Level Architecture

The system uses an **Actor Model** design to decouple the UI from the heavy process management.

* **Main Thread (TUI):** Purely for rendering. Listens to state updates.
* **Supervisor (The Brain):** An async Tokio task that manages the `State`. It owns the "Queue" and "Active Runners".
* **Workers (The Hands):** Independent async tasks. One worker per active mission. They execute shell commands and stream logs back to the Supervisor.

---

## 3. Detailed Product Requirements (PRD)

### Feature 1: The Dashboard (TUI)

* **Objective:** Provide an "at-a-glance" status of all parallel missions.
* **Requirements:**
* **Mission List:** A table showing `ID`, `Task Name`, `Status` (Queued, Running, Review, Done, Fail), and `Duration`.
* **Detail View:** A split pane showing the live log stream (`stdout`/`stderr`) of the *selected* mission.
* **Resource Monitor:** A footer showing CPU usage or total active Git Worktrees.


* **Key Inputs:**
* `Arrow Keys`: Navigate list.
* `Enter`: Zoom/Details.
* `i`: Inspect (Context Switch).
* `q`: Quit (Triggers cleanup).



### Feature 2: The Sandbox Engine (Isolation)

* **Objective:** Prevent file locking and cross-contamination between agents.
* **Requirements:**
* **Worktree Factory:** Programmatically execute `git worktree add -b hive/mission-{id} .hive/runners/{id}`.
* **Context Inheritance:** Each worktree inherits the existing project setup (including `.mission/` if present).
* **Mission Reset:** Clear or reset `.mission/mission.md` to avoid inheriting previous mission state.
* **Mission Execution:** Run mission-toolkit commands directly in the worktree context.
* **Cleanup:** On success/failure, execute `git worktree remove` and delete the directory.



### Feature 3: The Mission Lifecycle

* **Objective:** Standardize the agent workflow.
* **States:**
1. `QUEUED`: Waiting for a free slot (Max concurrency limit, e.g., 4).
2. `PROVISIONING`: Creating the git worktree and resetting mission state.
3. `PLANNING`: Running `/m.plan` to create mission.md.
4. `APPLYING`: Running `/m.apply` to execute the mission.
5. `REVIEW_NEEDED`: AI finished. Waiting for human.
6. `UNDER_REVIEW`: Human is currently in the shell.
7. `COMPLETING`: Human approved. Running `/m.complete` (archival/metrics).
8. `DONE`: Mission completed and cleaned up.



### Feature 4: The "Inspect" Gate (Killer Feature)

* **Objective:** Allow human intervention without stopping the world.
* **Requirements:**
* Suspend the TUI rendering loop.
* Spawn a configured `$SHELL` inside the specific worktree path (`.hive/runners/{id}`).
* Restore the TUI exactly where it left off upon shell exit.



---

## 4. Actionable Implementation Plan

We will build this in **4 Phases**.

### Phase 1: The Skeleton & TUI Harness (Day 1-2)

**Goal:** A running app that shows fake tasks updating in real-time. No git, no real execution.

* **Step 1.1:** `cargo new hive`. Add dependencies: `tokio`, `ratatui`, `crossterm`, `anyhow`.
* **Step 1.2:** Implement `src/state.rs`. Define `MissionState` and the global `Store`.
* **Step 1.3:** Implement `src/tui.rs`. Set up the Ratatui loop.
* **Step 1.4:** Create a "Mock Runner" that just sleeps for 5 seconds and prints random logs.
* **Checkpoint:** You run `cargo run`, see a dashboard, and "tasks" move from Queued -> Done.

### Phase 2: The Context Switcher (Day 3)

**Goal:** Implement the "Inspect" feature. This is the hardest TUI challenge, so we tackle it early.

* **Step 2.1:** Implement `src/ops/shell.rs`. Write the function that suspends `raw_mode`, runs `Command::new("bash")`, and restores `raw_mode`.
* **Step 2.2:** Bind the `i` key in the TUI to call this function.
* **Checkpoint:** You select a mock task, press `i`, get dropped into a terminal, type `ls`, type `exit`, and the TUI reappears.

### Phase 3: The Worktree Engine (Day 4-5)

**Goal:** Replace the Mock Runner with real Git logic.

* **Step 3.1:** Implement `src/ops/git.rs`. wrappers for `git worktree add/remove`.
* **Step 3.2:** Implement `src/ops/runner.rs`.
* It should take a mission intent string.
* Clear existing `.mission/mission.md` to start fresh.
* Run `/m.plan "intent"`, then `/m.apply` directly in the worktree (mocked with scripts first).
* Capture `stdout` and send it to the UI channel.


* **Checkpoint:** The app actually creates folders in `.hive/runners/` and deletes them when done.

### Phase 4: Integration & Safety (Day 6)

**Goal:** Connect to the real `mission-toolkit` and handle crashes.

* **Step 4.1:** **The Cleanup Handler**. Use `ctrlc` crate to trap exit signals and run a cleanup script that deletes stale worktrees.
* **Step 4.2:** **Conflict Detection.** If `git worktree add` fails (branch exists), handle it gracefully.
* **Checkpoint:** "The Hive" is fully functional.

---

## 5. Technical Stack & Dependencies

Add these to your `Cargo.toml`:

```toml
[dependencies]
# Async Runtime
tokio = { version = "1", features = ["full"] }

# TUI & Input
ratatui = "0.26"
crossterm = "0.27"

# Error Handling & logging
anyhow = "1.0"

# CLI Argument parsing
clap = { version = "4.0", features = ["derive"] }

# Helper for async channels
tokio-util = "0.7" 

# Signal handling (for cleanup)
ctrlc = "3.0"

```

## 6. Directory Structure

```text
src/
├── main.rs           # Entry point. Sets up Tokio runtime and Channels.
├── state.rs          # Shared data structures (Arc<Mutex<AppState>>).
├── events.rs         # Enums for Events (KeyInput, WorkerLog, WorkerStatus).
├── tui/
│   ├── mod.rs
│   ├── app.rs        # The TUI draw loop.
│   └── components.rs # Reusable UI widgets (ProgressBar, LogWindow).
└── ops/
    ├── mod.rs
    ├── supervisor.rs # The Brain. Manages the worker pool.
    ├── worker.rs     # The Agent. Runs the sequence (Git -> Apply -> Verify).
    ├── git.rs        # Git command wrappers.
    └── shell.rs      # The suspend/resume logic.

```
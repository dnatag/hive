# MISSION TOOLKIT BACKLOG

## DECOMPOSED INTENTS
(Sub-intents from Track 4 Epic requests that need separate missions)
- [ ] Initialize Hive project structure with Tokio and Ratatui dependencies, and implement the basic Supervisor actor loop (from Epic: Create Hive App)
- ✅ COMPLETED [2025-12-24]: Implement the GitOps module to manage creating, resetting, and cleaning up git worktrees for mission isolation (from Epic: Create Hive App)
- ✅ COMPLETED [2025-12-24]: Create the TUI layout and event handling system using Ratatui to render status and capture user input (from Epic: Create Hive App)
- ✅ COMPLETED [2025-12-29]: Implement the Worker actor logic to execute Mission Toolkit commands (plan, apply, complete) within worktrees (from Epic: Create Hive App)
- ✅ COMPLETED [2025-12-29]: Integrate the Supervisor with Workers and TUI to support queuing and monitoring of parallel missions (from Epic: Create Hive App)

## REFACTORING OPPORTUNITIES  
(Detected duplication patterns that need DRY missions)
- Pattern: [Description] - Files: [file1, file2, file3] - Added: [YYYY-MM-DD]

## FUTURE ENHANCEMENTS
(Ideas and improvements for later consideration)

---

**Format for completed items:**
- ✅ COMPLETED [YYYY-MM-DD]: [Original intent description]

**Format for refactoring opportunities:**
- [ ] Extract [pattern name] from [file list] (detected: [YYYY-MM-DD])

**Format for decomposed intents:**
- [ ] [Sub-intent 1] (from Epic: [original request])
- [ ] [Sub-intent 2] (from Epic: [original request])

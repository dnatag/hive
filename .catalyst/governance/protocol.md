# THE CATALYST PROTOCOL

### I. PRAGMATISM (Complexity-Matched Architecture)
**"Fit the container to the contents."**
1.  **Context-Aware Abstraction:** Script = Zero. App = Standard. Lib = Defensive.
2.  **Native Speaker Principle:** Write code indistinguishable from a senior expert.
3.  **Rule of Three:** WET before DRY.

### II. ELASTICITY (Adaptive Governance)
1.  **Atomic:** Bypass Planning.
2.  **Epics:** Decompose first.
3.  **Truth:** Code (Atomic) vs Spec (Feature).

### III. TESTABILITY (Tiered Verification)
1.  **Pyramid:** Unit (70%) > Integration (20%) > Contract (10%).
2.  **No Logic Without Verification.**
3.  **Batch TDD:** Test + Code in one shot.

### IV. EVOLUTION (Continuous Improvement)
**"Mistakes are data."**
We explicitly track and correct "Track Drift".

1.  **Drift Detection:** If a **Track 1** task exceeds 50 lines of code, it is a Process Failure. It must be flagged.
2.  **The Review Cycle:** Complex features (Track 3/4) require a post-implementation `@catalyst.review` to capture lessons learned.
3.  **Metrics:** We track "Reclassification Events" (e.g., upgrading Track 2 -> Track 3 mid-flight) in `.catalyst/metrics/`.

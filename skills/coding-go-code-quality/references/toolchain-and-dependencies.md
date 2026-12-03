# Go toolchain and dependencies

Verify Go version and dependency claims when they affect a design, implementation, or review decision. Work from the affected package or module, especially in repositories with several modules or a workspace. Inspect the applicable `go.mod`, any active `go.work`, replacements, and the build or CI configuration relevant to the assignment. Distinguish the version declared by the project, the toolchain used by the relevant build, and the locally available toolchain.

Before recommending a dependency API, identify the selected version or replacement. Read the relevant local package source or use a targeted command such as `GOTOOLCHAIN=local go doc package.Symbol` from the affected module. Check the signature and the behavior the plan relies on. For example, before proposing `mock.InOrder`, confirm that the project's selected Testify package exports it.

Use the locally available toolchain and sources for this investigation. If verification requires an unavailable toolchain or dependency, report the exact unverified claim and what depends on it. Record verified facts with the source location or command and the design consequence. For claims about shared state or cancellation, trace the application behavior using [coding-go-concurrency](../../coding-go-concurrency/SKILL.md).

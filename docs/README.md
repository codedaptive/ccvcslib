# Code Chi VCS library: documentation

Start with the [README](../README.md): what the library is, how to install it and a quick start.

| Read | For |
|---|---|
| [`../README.md`](../README.md) | what it is, install, quick start, the groups of questions |
| [`../src/vcs.rs`](../src/vcs.rs) | every question of the `Vcs` trait, with what it takes, answers and refuses |
| [`../src/git_vcs.rs`](../src/git_vcs.rs) | `GitVcs`, the git answers, and the time limits on its calls |
| [`../examples/quick_start.rs`](../examples/quick_start.rs) | a small program that asks a few questions |
| [`../examples/what_changed.rs`](../examples/what_changed.rs) | what changed between two revisions, and who made the later one |
| [`../examples/refusals.rs`](../examples/refusals.rs) | the answers given when a question cannot or must not be answered |
| [`../examples/guarded_move.rs`](../examples/guarded_move.rs) | moving a ref only when it is where the caller expects |
| [`../CHANGELOG.md`](../CHANGELOG.md) | what each version brings |
| [`../SECURITY.md`](../SECURITY.md) | what the design guarantees, and how to report a vulnerability |
| [`../CONTRIBUTING.md`](../CONTRIBUTING.md) | how to file an issue or send a pull request |
| [`LICENSES_THIRD_PARTY.md`](LICENSES_THIRD_PARTY.md) | the licence of the one dependency |

The API documentation is in the source. Build it locally with:

```bash
cargo doc --open
```

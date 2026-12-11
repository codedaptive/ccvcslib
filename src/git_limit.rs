//! `GitLimit`: whether one git call of the crate is time-limited, and how.

/// How long a git call may run. Crate-private: the question decides it, never a caller of the crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GitLimit {
    /// A read, except the build id's two, the stored contents and the remote listing (see `Unlimited`), or a write of
    /// objects, other than the index writers (see `BoundedWrite`): stopped when stuck or past its
    /// cap (`git_limit_bounds`), since a tool call waits on it.
    Bounded,
    /// A bounded run of an index writer (`read-tree`, `update-index`, `add --sparse -A`, `write-tree`),
    /// wherever it runs, a private index included, or the signing `commit-tree` of questions 90 and 91
    /// (`git_run_signing`): never taken as stuck, only stopped past its cap (`git_limit_bounds`). A writer's work is
    /// disk work, and a git waiting on a busy disk shows neither a running thread nor CPU growth, so the stuck check
    /// would stop a writer that is still working; the signer may wait on an agent, a pinentry or a key's touch,
    /// which shows neither either (section 27 step 6, rule 7).
    BoundedWrite,
    /// A copy or write of a working copy (clone, checkout, init, add, update-index): it takes as long as the
    /// repository needs, and stopping it halfway would leave a partial copy or index behind. Also the build id's two
    /// reads (the working tree's diff, its untracked entries): stopping either would leave the build id unknown.
    /// Question 14's stored contents, whose size is the caller's. And the network calls (the remote listing, fetch,
    /// push), which wait on the network, and packing the store, which takes as long as the store needs. And the ref
    /// writes (question 52's update-ref, question 53's symbolic-ref): they run the repository's reference-transaction
    /// hook, which may be silent and slow, and stopped mid-transaction they would leave the ref's `.lock` behind.
    Unlimited,
}

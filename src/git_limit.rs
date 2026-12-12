/// How long a git call may run. Crate-private: the question decides it, never a caller of the crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GitLimit {
    Bounded,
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

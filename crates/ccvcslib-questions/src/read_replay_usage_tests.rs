// codechi:test zut
//! Unit tests of `read_replay_usage` over `replay -h` exits and usage texts written as literals.

use super::read_replay_usage::read_replay_usage;
use ccvcslib_data::ReplayUsage;
use ccvcslib_data::{VcsError, VcsFailure};

/// git 2.56's usage, captured from its `replay -h` (which exits 0).
const USAGE_2_56: &str = "usage: (EXPERIMENTAL!) git replay ([--contained] --onto=<newbase> | --advance=<branch> | \
--revert=<branch>)\n       [--ref=<ref>] [--ref-action=<mode>] [--linearize] <revision-range>\n\n\
    --[no-]contained      update all branches that point at commits in <revision-range>\n\
    --onto <revision>     replay onto given commit\n\
    --advance <branch>    make replay advance given branch\n\
    --revert <branch>     revert commits onto given branch\n\
    --ref <branch>        reference to update with result\n\
    --ref-action <mode>   control ref update behavior (update|print)\n\
    --[no-]linearize      drop merge commits, replaying only non-merge commits\n";

/// git 2.44's usage: no `--ref-action` (it prints the updates by default).
const USAGE_2_44: &str = "usage: (EXPERIMENTAL!) git replay ([--contained] --onto <newbase> | --advance <branch>) \
<revision-range>...\n\n\
    --[no-]advance <branch>\n                          make replay advance given branch\n\
    --[no-]onto <revision>\n                          make replay replay onto given commit\n\
    --[no-]contained      advance all branches contained in revision-range\n";

const MISSING: &str = "git: 'replay' is not a git command. See 'git --help'.\n";

#[test]
fn read_replay_usage_reads_each_answer() {
    let failed = |message: &str, exit_status| Err(VcsError::Failed(VcsFailure::new(message, exit_status)));
    for (status, stdout, stderr, expected) in [
        (Some(0), USAGE_2_56, "", Ok(ReplayUsage::Present { ref_action: true })),
        (Some(129), USAGE_2_56, "", Ok(ReplayUsage::Present { ref_action: true })),
        (Some(129), "", USAGE_2_56, Ok(ReplayUsage::Present { ref_action: true })),
        (Some(129), USAGE_2_44, "", Ok(ReplayUsage::Present { ref_action: false })),
        (Some(1), "", MISSING, Ok(ReplayUsage::Missing)),
        (None, "", MISSING, failed("git: 'replay' is not a git command. See 'git --help'.", None)),
        (Some(0), "replay\n", "", failed("replay -h exited 0 with no usage: \"replay\"", None)),
        (Some(128), "", "fatal: something else\n", failed("fatal: something else", Some(128))),
        (Some(129), "usage: git frobnicate\n", "", failed("usage: git frobnicate", Some(129))),
    ] {
        assert_eq!(read_replay_usage(status, stdout.as_bytes(), stderr.as_bytes()), expected, "{status:?} {stdout:?}");
    }
}

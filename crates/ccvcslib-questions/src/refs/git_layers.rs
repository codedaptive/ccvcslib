use crate::{git_merge_base, read_request};
use ccvcslib_data::{GitEnvPolicy, Layer, Revision, VcsError};
use ccvcslib_run_api::{reply_bytes, GitRun};
use ccvcslib_text::parse_layer_changes;
use std::path::Path;

pub(crate) fn git_layers(
    run: &impl GitRun,
    policy: GitEnvPolicy,
    dir: &Path,
    chain: Vec<(Option<String>, Revision)>,
) -> Result<Vec<Layer>, VcsError> {
    let mut layers: Vec<Layer> = Vec::with_capacity(chain.len());
    for (branch, commit) in chain {
        let (base, changes) = match layers.last() {
            None => (None, Vec::new()),
            Some(above) => {
                let base = git_merge_base(run, policy, dir, &commit, &above.commit)?;
                let args = ["diff-tree", "-r", "--no-renames", "--no-abbrev", "-z", &above.commit.0, &commit.0];
                let reply = run.reply(&read_request(dir, &args, policy))?;
                (base, parse_layer_changes(&reply_bytes(reply)?)?)
            }
        };
        layers.push(Layer { branch, commit, base, changes });
    }
    Ok(layers)
}

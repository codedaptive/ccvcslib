use crate::GitEnvPolicy;

#[derive(Debug, Clone, Copy)]
pub struct GitVcs {
    pub policy: GitEnvPolicy,
}

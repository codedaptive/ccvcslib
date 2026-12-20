use crate::{GitAsked, GitScripted};
use std::collections::VecDeque;
use std::sync::Mutex;

mod asked;
mod git_run;
mod new;
mod next;

pub struct ScriptedGitRun {
    state: Mutex<Script>,
}

struct Script {
    answers: VecDeque<GitScripted>,
    asked: Vec<GitAsked>,
}

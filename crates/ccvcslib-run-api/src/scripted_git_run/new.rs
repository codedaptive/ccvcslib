use super::{Script, ScriptedGitRun};
use crate::GitScripted;
use std::sync::Mutex;

impl ScriptedGitRun {
    pub fn new(answers: Vec<GitScripted>) -> Self {
        Self { state: Mutex::new(Script { answers: answers.into(), asked: Vec::new() }) }
    }
}

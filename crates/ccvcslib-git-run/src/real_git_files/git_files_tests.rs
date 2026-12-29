// codechi:test zit
use crate::{RealGitFiles, TempDir};
use ccvcslib_run_api::{git_files_contract, GitFilesFixture, ScriptedPath};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Directory(TempDir);

#[cfg(unix)]
impl Drop for Directory {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(self.0.path.join("denied"), fs::Permissions::from_mode(0o700));
    }
}

impl GitFilesFixture for Directory {
    type Files = RealGitFiles;

    fn root(&self) -> &Path {
        &self.0.path
    }

    fn files(&self, _: Vec<(PathBuf, ScriptedPath)>) -> Self::Files {
        let folder = self.root().join("folder");
        fs::create_dir(&folder).expect("folder");
        fs::write(folder.join("z"), []).expect("folder entry");
        fs::write(folder.join("a"), b"a\0\xff\n").expect("file bytes");
        fs::create_dir(folder.join("sub")).expect("subfolder");
        fs::write(folder.join("sub/b"), b"b").expect("subfolder entry");
        fs::create_dir_all(self.root().join("implicit/deep")).expect("implicit folders");
        fs::write(self.root().join("implicit/deep/leaf"), b"implicit").expect("implicit leaf");
        fs::write(self.root().join("implicit/deep/second"), []).expect("second implicit leaf");
        fs::write(self.root().join("implicit/direct"), []).expect("direct implicit file");
        #[cfg(unix)]
        {
            use std::os::unix::fs::{symlink, PermissionsExt};
            symlink(folder.join("a"), self.root().join("link")).expect("link");
            symlink(&folder, self.root().join("parent_link")).expect("parent link");
            symlink(self.root().join("parent_link"), self.root().join("chain")).expect("chained parent link");
            symlink(folder.join("sub"), self.root().join("deep")).expect("deep link");
            fs::create_dir_all(self.root().join("nest/inner")).expect("link parents");
            symlink("../../folder/a", self.root().join("nest/inner/relative")).expect("relative link");
            symlink("cycle-b", self.root().join("cycle-a")).expect("cycle a");
            symlink("cycle-a", self.root().join("cycle-b")).expect("cycle b");
            let denied = self.root().join("denied");
            fs::create_dir(&denied).expect("denied folder");
            fs::set_permissions(denied, fs::Permissions::from_mode(0o000)).expect("deny traversal");
            let refused = self.root().join("refused");
            fs::write(&refused, []).expect("refused file");
            fs::set_permissions(refused, fs::Permissions::from_mode(0o000)).expect("deny read");
        }
        RealGitFiles
    }

    fn temp_dir(&self) -> PathBuf {
        std::env::temp_dir()
    }

    fn cwd(&self) -> PathBuf {
        std::env::current_dir().unwrap()
    }

    #[cfg(unix)]
    fn can_refuse(&self) -> bool {
        use std::os::unix::fs::MetadataExt;
        self.root().metadata().expect("fixture owner").uid() != 0
    }

    #[cfg(unix)]
    fn assert_cycle(&self, error: &std::io::Error) {
        assert_eq!(error.raw_os_error(), Some(libc::ELOOP));
    }

    fn with_home(&self, home: Option<&Path>, check: impl FnOnce(Self::Files)) {
        const CHILD: &str = "CCVCSLIB_FILES_HOME_CHILD";
        let row = if home.is_some() { "set" } else { "unset" };
        if let Some(selected) = std::env::var_os(CHILD) {
            if selected == row {
                check(RealGitFiles);
            }
            return;
        }
        let mut child = Command::new(std::env::current_exe().expect("test binary"));
        child.args(["--exact", "real_git_files::git_files_tests::real_git_files_meets_contract", "--test-threads=1"]);
        child.env(CHILD, row).env_remove("USERPROFILE").env_remove("HOME");
        if let Some(path) = home {
            child.env("HOME", path);
        }
        let result = child.output().expect("home child");
        assert!(result.status.success(), "home {row}: {result:?}");
        assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed"), "home {row}: {result:?}");
    }
}

#[test]
fn real_git_files_meets_contract() {
    git_files_contract(&Directory(TempDir::new("files-contract")));
}

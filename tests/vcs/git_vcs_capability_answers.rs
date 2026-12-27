// codechi:test zit
//! Checks that the reads through `GitVcsUnder` answer as `GitVcs`'s do on a real repository, and that every other
//! capability method answers through both something other than the default `Unavailable`.

use crate::test_repo::TempDir;
use ccvcslib::{CallControl, GitVcs, VcsError};

macro_rules! assert_answers {
    ($vcs:ident; $($method:ident($dir:ident $(, $arg:expr)*)),+ $(,)?) => {{
        assert_answers_one!($vcs; $($method($dir $(, $arg)*)),+);
        let $vcs = $vcs.under(CallControl::default());
        assert_answers_one!($vcs; $($method($dir $(, $arg)*)),+);
    }};
}

macro_rules! assert_answers_one {
    ($vcs:ident; $($method:ident($dir:ident $(, $arg:expr)*)),+ $(,)?) => {{
        let rows = [$(
            {
                let temp = TempDir::new(stringify!($method));
                let $dir = temp.path.as_path();
                (stringify!($method), matches!($vcs.$method($dir $(, $arg)*), Err(VcsError::Unavailable)))
            },
        )+];
        let unavailable: Vec<_> = rows.iter().filter_map(|(name, missing)| missing.then_some(*name)).collect();
        assert!(unavailable.is_empty(), "answered Unavailable (missing forward?): {unavailable:?}");
    }};
}

#[test]
fn own_methods_answer() {
    let temp = TempDir::new("under-own-methods");
    let vcs = GitVcs::default().under(CallControl::default());
    for (method, unavailable) in [
        ("release_tags", matches!(vcs.release_tags(&temp.path), Err(VcsError::Unavailable))),
        ("hooks_dir", matches!(vcs.hooks_dir(&temp.path), Err(VcsError::Unavailable))),
    ] {
        assert!(!unavailable, "{method} answered Unavailable");
    }
}

macro_rules! assert_read_answers {
    ($plain:ident, $under:ident, $repo:expr; $($method:ident($($arg:expr),*)),+ $(,)?) => {{
        let rows = [$(
            (stringify!($method), format!("{:?}", $plain.$method($repo $(, $arg)*)),
                format!("{:?}", $under.$method($repo $(, $arg)*))),
        )+];
        for (method, plain, under) in rows {
            assert_eq!(under, plain, "{method} differs under default control");
        }
    }};
}

#[test]
fn reads_answers() {
    use crate::git_fixture::git_out;
    use crate::test_repo::{add_worktree, git, init_repo};
    use ccvcslib::{ChangesSince, Listing, Revision, SeriesRange, VcsReads};
    use std::path::Path;

    let temp = TempDir::new("under-read-answers");
    let main = init_repo(&temp.join("repo"));
    let base = Revision(git_out(&main, &["rev-parse", "HEAD"]));
    let branch = git_out(&main, &["branch", "--show-current"]);
    git(&main, &["checkout", "-q", "-b", "comparison"]);
    std::fs::write(main.join("side.txt"), "side\n").unwrap();
    git(&main, &["add", "side.txt"]);
    git(&main, &["commit", "-q", "-m", "side"]);
    git(&main, &["branch", "side"]);
    std::fs::write(main.join("comparison.txt"), "comparison\n").unwrap();
    git(&main, &["add", "comparison.txt"]);
    git(&main, &["commit", "-q", "-m", "comparison"]);
    git(&main, &["tag", "-a", "comparison-tag", "-m", "comparison tag"]);
    git(&main, &["checkout", "-q", &branch]);
    std::fs::write(main.join("main.txt"), "main\n").unwrap();
    git(&main, &["add", "main.txt"]);
    git(&main, &["commit", "-q", "-m", "main"]);
    git(&main, &["merge", "-q", "--no-ff", "side", "-m", "merge"]);
    let repo = temp.join("linked");
    add_worktree(&main, &repo);
    std::fs::write(repo.join("README.md"), "dirty tracked file\n").unwrap();
    std::fs::write(repo.join("untracked.txt"), "untracked\n").unwrap();
    std::fs::create_dir(repo.join("untracked-folder")).unwrap();
    std::fs::write(repo.join("untracked-folder/file"), "untracked\n").unwrap();
    std::fs::write(repo.join(".gitignore"), "ignored-folder/\n").unwrap();
    std::fs::create_dir(repo.join("ignored-folder")).unwrap();
    std::fs::write(repo.join("ignored-folder/file"), "ignored\n").unwrap();
    let vcs = GitVcs::default();
    let under = vcs.under(CallControl::default());
    let id = Revision(git_out(&repo, &["rev-parse", "HEAD"]));
    let range = || SeriesRange { base: base.clone(), tip: id.clone() };
    for group in [
        vec![format!("{:?}", vcs.dirty_paths(&repo)), format!("{:?}", vcs.ignored_folders(&repo)),
             format!("{:?}", vcs.nested_repositories(&repo)), format!("{:?}", vcs.untracked_folders(&repo))],
        vec![format!("{:?}", vcs.ignore_rule_files(&repo)), format!("{:?}", vcs.untracked_entries(&repo)),
             format!("{:?}", vcs.partial_paths(&repo))],
        vec![format!("{:?}", vcs.shared_store(&repo)), format!("{:?}", vcs.own_store(&repo)),
             format!("{:?}", vcs.working_copy_root(&repo))],
        vec![format!("{:?}", vcs.resolve_revision(&repo, "HEAD")),
             format!("{:?}", vcs.common_ancestor(&repo, "comparison")),
             format!("{:?}", vcs.ref_value(&repo, "refs/heads/comparison"))],
        vec![format!("{:?}", vcs.commits_between(&repo, &base, &id)),
             format!("{:?}", vcs.first_parent_line(&repo, &base, &id))],
    ] {
        for (index, answer) in group.iter().enumerate() {
            for other in &group[index + 1..] {
                assert_ne!(answer, other, "fixture answers must have distinct Debug strings");
            }
        }
    }
    assert_ne!(format!("{:?}", vcs.resolve_revision(&repo, "comparison")), format!("{:?}", vcs.common_ancestor(&repo, "comparison")));
    assert_ne!(format!("{:?}", vcs.resolve_revision(&repo, "refs/tags/comparison-tag")), format!("{:?}", vcs.ref_value(&repo, "refs/tags/comparison-tag")));
    assert_ne!(format!("{:?}", vcs.tracked_changes(&repo)), format!("{:?}", vcs.mid_rewrite(&repo)));
    assert_eq!(vcs.can_replay(&repo), Ok(true));
    assert_ne!(format!("{:?}", vcs.mid_rewrite(&repo)), format!("{:?}", vcs.can_replay(&repo)));
    assert_ne!(format!("{:?}", vcs.tracked_changes(&repo.join("src"))), format!("{:?}", vcs.can_replay(&repo.join("src"))));
    assert_read_answers!(vcs, under, repo.as_path();
        revision(),
        resolve_revision("HEAD"),
        resolve_revision("comparison"),
        resolve_revision("refs/tags/comparison-tag"),
        changed_between(&base, &id),
        changes(&ChangesSince::LastRevision),
        dirty_paths(),
        tracked_changes(),
        files(),
        is_ignored(Path::new("file")),
        ignored_folders(),
        ignore_rule_files(),
        nested_repositories(),
        own_repository(),
        untracked_folders(),
        shared_store(),
        sibling_working_copies(),
        working_copy_root(),
        revision_distance(&base, &id),
        common_ancestor("comparison"),
        mid_rewrite(),
        uncommitted_paths(),
        file_at_revision(&id, "f"),
        files_at_revision(&id),
        stored_contents(&[]),
        stored_contents_up_to(&[], 10),
        stored_file_size(&id, Path::new("README.md")),
        tracked_entries(),
        file_bytes_at_revision(&id, "f"),
        added_lines(&id, &[]),
        nested_repository_pins(),
        uncommitted_diff(),
        untracked_entries(),
        working_tree_diff(&base),
        ref_value("refs/heads/comparison"),
        ref_value("refs/tags/comparison-tag"),
        refs_under("refs/"),
        is_valid_ref_name("refs/heads/main"),
        own_store(),
        checked_out(),
        working_copy_changes(),
        partial_paths(),
        commit_details(&id),
        commits_between(&base, &id),
        first_parent_line(&base, &id),
        merge_base(&base, &id),
        is_ancestor(&base, &id),
        change_identity(&id),
        series_comparison(range(), range()),
        tree_entry(&id, Path::new("f")),
        message_trailers("m"),
        bytes_only_reached_by(&[]),
        listing_size(Listing::Status),
        can_replay(),
        message_with_trailers("m", &[]),
        system_version(),
        index_entries(),
        commit_signature(&id),
        is_sparse(),
        tracks_path("README.md"),
        folder_ignored_files(),
        folder_ignored_folders(),
        sparse_leaves_out("README.md"),
        ignore_rule_files_by_role(),
        worktree_link(),
        head_watch_paths(),
        file_kind_settings(),
        sparse_patterns(),
        sparse_watch_paths(),
        config_origin("core.hooksPath"),
        lineage(),
        lineage_along(&["side"]),
        lineage_watch_paths(),
        uncommitted_diff_as_stored(),
    );
    assert_read_answers!(vcs, under, repo.join("src").as_path();
        tracked_changes(),
        can_replay(),
    );
}

#[test]
fn writes_answers() {
    use ccvcslib::{Expected, RefMove, Revision, VcsWrites};

    let vcs = GitVcs::default();
    let id = Revision("a".repeat(40));
    let moves = [RefMove { name: "refs/heads/main".into(), expected: Expected::MustNotExist, new: Some(id.clone()) }];
    assert_answers!(vcs;
        record_nested_repository(dir, "p", &id),
        track_paths_with_kinds(dir, &[]),
        stage_all(dir),
        commit_index(dir, "n", "e", "m"),
        move_refs(dir, &moves, None),
        put_on_branch(dir, "refs/heads/main", None),
        commit_tree(dir, &id, &[], "m", None, None),
        commit_tree_signed_if_configured(dir, &id, &[], "m", None, None),
        merge_trees(dir, &id, &id, None, &id),
        replay_onto(dir, &id, "refs/heads/main", &id, &id),
        files_as_tree(dir, &id, &[]),
        index_as_tree(dir),
        tree_with_paths(dir, &id, &id, &[]),
        pack_store(dir),
        write_blob(dir, b"x"),
        tree_of_entries(dir, &[]),
    );
}

#[test]
fn working_copies_answer() {
    use ccvcslib::{Revision, VcsWorkingCopies};

    let vcs = GitVcs::default();
    let id = Revision("a".repeat(40));
    let paths = ["d".to_string()];
    assert_answers!(vcs;
        make_working_copy_at(dir, &id, &dir.join("copy")),
        make_repository(dir),
        copy_repository_at(dir, &id, &dir.join("copy")),
        set_index(dir, &id),
        move_working_copy(dir, &id, &id),
        write_paths_from(dir, &id, &paths),
        make_empty_working_copy(dir, &dir.join("copy"), &id, None),
        fill_working_copy(dir),
        choose_paths(dir, &paths),
        add_paths(dir, &paths),
        remove_working_copy(dir, &dir.join("copy"), false),
        sparse_off(dir),
    );
}

#[test]
fn remotes_answer() {
    use ccvcslib::{PushCheck, RefPush, Revision, VcsRemotes};

    let vcs = GitVcs::default();
    let pushes = [RefPush {
        local: Some(Revision("a".repeat(40))),
        remote_ref: "refs/heads/main".into(),
        check: PushCheck::MustNotExist,
    }];
    assert_answers!(vcs;
        remote_refs(dir, "", &[]),
        remote_push_urls(dir, ""),
        fetch_ref(dir, "", "refs/heads/a", "refs/heads/b"),
        push_refs(dir, "", &pushes, None),
        push_refs_atomic(dir, "", &pushes, None),
        push_refs_with_messages(dir, "", &pushes, None),
        push_refs_atomic_with_messages(dir, "", &pushes, None),
    );
}

#[test]
fn hooks_answer() {
    use ccvcslib::{Revision, VcsHooks};

    let vcs = GitVcs::default();
    let id = Revision("a".repeat(40));
    assert_answers!(vcs;
        hooks_folder(dir),
        commit_with_hooks(dir, &id, &[], "m", None, None),
        commit_with_hooks_signed_if_configured(dir, &id, &[], "m", None, None),
    );
}

## VcsReads::stored_contents_up_to
- Defaults to `VcsError::Unavailable`. `src/interfaces/vcs_reads_tests.rs::every_vcs_reads_method_defaults_to_unavailable`
- The blanket implementation forwards to `Vcs`, so `GitVcs` answers through `VcsReads`. `src/interfaces/vcs_reads_tests.rs::git_vcs_answers_stored_contents_up_to_through_vcs_reads`
- The `Vcs` method belongs to exactly one capability, `VcsReads`. `src/interfaces/vcs_tests.rs::capability_union::every_vcs_method_is_in_exactly_one_capability`

## VcsReads::stored_file_size
- Defaults to `VcsError::Unavailable`. `src/interfaces/vcs_reads_tests.rs::every_vcs_reads_method_defaults_to_unavailable`
- The blanket implementation forwards to `Vcs`, so `GitVcs` answers through `VcsReads`. `src/interfaces/vcs_reads_tests.rs::git_vcs_answers_stored_contents_up_to_through_vcs_reads`
- The `Vcs` method belongs to exactly one capability, `VcsReads`. `src/interfaces/vcs_tests.rs::capability_union::every_vcs_method_is_in_exactly_one_capability`

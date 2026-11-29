# Graph Report - fix-worktree-new-excludes-folder  (2026-11-29)

## Corpus Check
- 286 files · ~112,019 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 3, .toml 1)

## Summary
- 3739 nodes · 10209 edges · 166 communities (142 shown, 24 thin omitted)
- Extraction: 87% EXTRACTED · 13% INFERRED · 0% AMBIGUOUS · INFERRED: 1332 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `05bc8bcb`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- drive
- targets_tests.rs
- rename
- sync/exec_tests.rs
- skills/plan_tests.rs
- json_cli.rs
- path
- rows_tests.rs
- after.rs
- apply_tests.rs
- scan_tests.rs
- merge_tests.rs
- scaffold/native.rs
- pipeline_tests.rs
- edit.rs
- audit/refs_tests.rs
- Ctx
- FakeForge
- quality_tests.rs
- check_tests.rs
- Env
- registry/status_tests.rs
- prune_tests.rs
- after_tests.rs
- workspace/status_tests.rs
- create_tests.rs
- detect_tests.rs
- deploy/native.rs
- sync_tests.rs
- need_tests.rs
- brew_beta_formula_tests.rs
- native_tests.rs
- Cmd
- registry/file_tests.rs
- run/exec_tests.rs
- license_tests.rs
- deploy_cli.rs
- brew_release_tests.rs
- new_tests.rs
- pr_cli.rs
- warn
- live.rs
- Finding
- Channel
- edit_tests.rs
- doctor/command.rs
- workspace/file_tests.rs
- stores_tests.rs
- deploy/run_tests.rs
- workspace_cli.rs
- resolve_tests.rs
- push/run_tests.rs
- web_tests.rs
- install_cli.rs
- sync_cli.rs
- message
- release_cli.rs
- main.rs
- asc_tests.rs
- brew_linux_tests.rs
- github_tests.rs
- setup_tests.rs
- push_tests.rs
- run_cli.rs
- diag/git_tests.rs
- run/run_tests.rs
- registry_cli.rs
- verbs_tests.rs
- snap_tests.rs
- install/run_tests.rs
- build_cli.rs
- push_cli.rs
- rename_cli.rs
- scaffold_cli.rs
- secrets_tests.rs
- pin/run_tests.rs
- release/run_tests.rs
- doctor_cli.rs
- store_page_tests.rs
- doctor/git_tests.rs
- prompt.rs
- audit_cli.rs
- complete_cli.rs
- hook_secrets_cli.rs
- process
- hook/command.rs
- rename/plan_tests.rs
- tests.rs
- parc_tests.rs
- settle_tests.rs
- windows_beta_tests.rs
- play_tests.rs
- doctor/run_tests.rs
- line_tests.rs
- registry/command.rs
- release/mod.rs
- audit/run_tests.rs
- artifact
- script_tests.rs
- reconciled
- pr_verbs_cli.rs
- orchestrate.rs
- deploy/command.rs
- audit/report_tests.rs
- pipeline.rs
- command_tests.rs
- args_tests.rs
- branch_cli.rs
- clean_cli.rs
- cli.rs
- super
- complete.rs
- parc_cli.rs
- request.rs
- rename/command.rs
- msstore_tests.rs
- install_all_tests.rs
- install
- PrCmd
- dirty_tests.rs
- slug.rs
- Registry
- which.rs
- target_tests.rs
- verbs.rs
- rename/plan.rs
- macos_export.rs
- workspace/command.rs
- Fake
- audit/report.rs
- worktree_new_cli.rs
- hook_cli.rs
- completions.rs
- need_cli.rs
- actrepo
- Directive (owner, 2026-11-23; split changed 2026-11-25): `actautoma` handles every git and gh workflow
- root_tests.rs
- pin/run.rs
- Level
- Vars
- utc
- WsCmd
- rename_isolation.rs
- Call
- HookCmd
- actrepo
- run
- Installed
- WtCmd
- no_direct_gh.rs
- Recorder
- actrepo

## God Nodes (most connected - your core abstractions)
1. `path()` - 149 edges
2. `message()` - 83 edges
3. `Ctx` - 69 edges
4. `FakeForge` - 66 edges
5. `Env` - 50 edges
6. `Cmd` - 40 edges
7. `warn()` - 34 edges
8. `plain()` - 33 edges
9. `rename()` - 32 edges
10. `world()` - 29 edges

## Surprising Connections (you probably didn't know these)
- `Context — 2026-11-29` --references--> `merging_from_the_copy_removes_the_copy_it_ran_in()`  [EXTRACTED]
  CONTEXT.md → tests/pr_cli.rs
- `Context — 2026-11-29` --references--> `delete_orphans()`  [EXTRACTED]
  CONTEXT.md → src/worktree/prune.rs
- `Context — 2026-11-29` --references--> `repo_move_finds_the_repositories_itself_and_a_dry_run_changes_nothing()`  [EXTRACTED]
  CONTEXT.md → tests/orchestrate_cli.rs
- `run()` --calls--> `rename()`  [INFERRED]
  src/branch/command.rs → src/branch/rename.rs
- `the_asset_is_named_as_the_cask_url_expects()` --calls--> `asset_name()`  [INFERRED]
  src/deploy/brew_beta_tests.rs → src/deploy/brew_beta.rs

## Import Cycles
- 1-file cycle: `src/registry/file.rs -> src/registry/file.rs`
- 1-file cycle: `src/worktree/list.rs -> src/worktree/list.rs`
- 2-file cycle: `src/deploy/brew.rs -> src/deploy/brew_release.rs -> src/deploy/brew.rs`

## Communities (166 total, 24 thin omitted)

### Community 0 - "drive"
Cohesion: 0.06
Nodes (55): drive(), Fake, Rec, rec(), a_failing_step_stops_names_itself_and_leaves_no_stage(), a_hash_that_cannot_be_read_fails(), a_missing_app_is_named(), a_stale_dmg_goes_and_a_run_that_makes_none_fails() (+47 more)

### Community 1 - "targets_tests.rs"
Cohesion: 0.07
Nodes (62): Inherit, delegate(), dispatch(), finish(), HEAVY_TARGETS, ignored(), in_dir(), kind_verb() (+54 more)

### Community 2 - "rename"
Cohesion: 0.06
Nodes (61): Opts, plan(), Step, Git, SetDefaultBranch, a_local_only_plan_renames_the_branch(), a_remote_plan_pushes_switches_the_default_and_refreshes_origin_head(), bad_branch_names_are_refused_with_the_name_in_the_message() (+53 more)

### Community 3 - "sync/exec_tests.rs"
Cohesion: 0.07
Nodes (61): execute(), execute_noting(), run(), run_all(), a_pull_fetches_the_branch_the_upstream_names_not_the_local_name(), a_pull_of_another_branch_fetches_it_fast_forward_only(), a_pull_of_the_checked_out_branch_merges_fast_forward_only(), a_push_pushes_that_branch_from_its_repo() (+53 more)

### Community 4 - "skills/plan_tests.rs"
Cohesion: 0.06
Nodes (53): exec_bit_is_kept(), init_overwrites_existing_files_and_links(), init_twice_is_idempotent(), ok(), project_name_in_a_path_names_the_directory(), scaffold(), template_symlink_becomes_a_symlink_to_the_rendered_sibling(), templates() (+45 more)

### Community 5 - "json_cli.rs"
Cohesion: 0.06
Nodes (44): prune_and_refresh(), run_list(), run_new(), run_prune(), json(), list(), Owner, parse() (+36 more)

### Community 6 - "path"
Cohesion: 0.08
Nodes (18): setup_args(), setup_args_pass_path_and_no_push(), setup_args_push_by_default(), command(), complete(), run(), PRE_COMMIT, PRE_PUSH (+10 more)

### Community 7 - "rows_tests.rs"
Cohesion: 0.07
Nodes (48): a_read_error_surfaces(), answer(), ask(), end_of_input_is_no(), only_y_and_yes_in_any_case_are_yes(), the_question_names_the_count_and_what_will_run(), Opts, push_all() (+40 more)

### Community 8 - "after.rs"
Cohesion: 0.08
Nodes (44): Context — 2026-11-29, DEFAULT_WAIT, main_worktree(), refresh(), a_program_that_finishes_in_time_succeeds_and_a_failing_one_still_fails(), a_program_that_takes_too_long_is_stopped_and_reported(), an_invalid_wait_fails_loudly_naming_the_variable(), env() (+36 more)

### Community 9 - "apply_tests.rs"
Cohesion: 0.08
Nodes (44): exists(), file_line(), Mode, Apply, Check, Diff, Force, symlink_line() (+36 more)

### Community 10 - "scan_tests.rs"
Cohesion: 0.10
Nodes (47): discover(), discover_all(), discover_pruning(), Found, PRUNED, a_dot_git_file_is_a_worktree_or_submodule_not_a_repository(), a_missing_root_or_a_file_root_finds_nothing_without_error(), a_pruned_name_as_a_file_or_a_suffix_is_not_pruned() (+39 more)

### Community 11 - "merge_tests.rs"
Cohesion: 0.11
Nodes (41): confirmed(), Opts, run(), a_conflicting_pr_whose_branch_merges_cleanly_is_updated_then_merged(), a_failing_backup_push_stops_before_the_merge_and_the_push(), a_failing_fetch_before_the_update_fails_loudly(), a_failing_local_update_fails_the_command_after_the_merge(), a_failing_merge_fails_and_leaves_the_local_branches_alone() (+33 more)

### Community 12 - "scaffold/native.rs"
Cohesion: 0.07
Nodes (38): a_git_repository_gets_the_hook_line_and_a_plain_folder_does_not(), check_ignores_the_skeleton_but_apply_seeds_it(), detected_type_drives_the_header_and_check_lists_missing(), explicit_type_wins_and_apply_writes_with_the_directory_name(), missing_target_fails_loudly(), ok(), report(), resolve() (+30 more)

### Community 13 - "pipeline_tests.rs"
Cohesion: 0.10
Nodes (45): candidates(), check_failure_aborts(), existing_directory_is_taken_without_asking_github(), fails_when_all_taken(), first_free(), git_tooling_domain_has_candidates(), github_failure_is_an_error(), is_one_component() (+37 more)

### Community 14 - "edit.rs"
Cohesion: 0.08
Nodes (37): add(), base(), provide(), read(), remove(), Scaffold, Source, Adopt (+29 more)

### Community 15 - "audit/refs_tests.rs"
Cohesion: 0.09
Nodes (47): compose_names(), env_names(), ident(), compose_names_find_several_on_one_line_and_keep_duplicates(), compose_names_ignore_bare_dollars_and_bad_starts(), compose_names_ignore_github_expressions(), compose_names_take_braced_variables_with_or_without_modifiers(), env_names_allow_spaces_around_the_name_and_before_the_equals() (+39 more)

### Community 16 - "Ctx"
Cohesion: 0.11
Nodes (33): asset_name(), bump_formula(), tag(), builds_dmg(), bump(), publish(), build_and_publish(), publish() (+25 more)

### Community 18 - "quality_tests.rs"
Cohesion: 0.10
Nodes (32): count(), lines(), row(), tracking(), ci(), lines(), pulls(), row() (+24 more)

### Community 19 - "check_tests.rs"
Cohesion: 0.12
Nodes (31): has_changes(), project(), readable(), a_clean_committed_cargo_project_gives_its_canonical_path(), a_linked_worktree_kept_inside_the_project_is_not_an_uncommitted_change(), a_missing_cargo_is_said_last(), a_missing_manifest_or_lockfile_is_named(), a_registered_path_that_is_gone_is_named() (+23 more)

### Community 20 - "Env"
Cohesion: 0.10
Nodes (26): Kind, Ios, Macos, stage_key(), submit(), upload(), upload(), stored() (+18 more)

### Community 21 - "registry/status_tests.rs"
Cohesion: 0.13
Nodes (31): list(), status_all(), status_one(), view(), all(), cell(), count(), git() (+23 more)

### Community 22 - "prune_tests.rs"
Cohesion: 0.19
Nodes (37): a_branch_never_pushed_is_not_removed_even_when_contained_in_the_base(), a_clean_worktree_detached_in_origin_base_holds_nothing_and_goes(), a_clean_worktree_of_a_merged_branch_is_removed_with_its_branch(), a_detached_worktree_with_its_own_commit_or_changes_is_kept(), a_dry_run_reports_and_touches_nothing(), a_failing_fetch_is_an_error_naming_it(), a_fresh_branch_at_the_base_tip_is_not_taken_for_merged(), a_merged_branch_is_deleted_even_when_the_local_head_does_not_contain_it() (+29 more)

### Community 23 - "after_tests.rs"
Cohesion: 0.17
Nodes (35): a_clean_worktree_holding_the_merged_head_is_removed_with_its_branch(), a_copy_with_local_changes_is_kept_with_a_warning(), a_dirty_worktree_holding_the_base_is_left_alone_with_a_warning(), a_dirty_worktree_holding_the_merged_head_is_kept_with_a_warning(), a_failing_actinstall_is_a_warning_and_a_failed_update(), a_failing_base_checkout_is_reported(), a_failing_fetch_says_the_pr_was_merged_and_stops(), a_failing_worktree_lookup_still_says_the_pr_was_merged() (+27 more)

### Community 24 - "workspace/status_tests.rs"
Cohesion: 0.10
Nodes (29): classify(), State, Ahead, Detached, Error, Missing, NoRemote, NotGit (+21 more)

### Community 25 - "create_tests.rs"
Cohesion: 0.13
Nodes (26): base_branch(), body(), candidates(), Opts, run(), a_detached_head_is_refused(), a_failing_branch_lookup_fails(), a_failing_diff_is_an_error_not_an_empty_diff() (+18 more)

### Community 26 - "detect_tests.rs"
Cohesion: 0.09
Nodes (30): a_cargo_crate_with_axum_is_an_api_otherwise_a_crate(), a_dart_package_is_a_package(), a_folder_that_cannot_be_read_is_an_error_not_unknown(), a_hook_that_is_not_executable_does_not_count(), a_pubspec_with_flutter_is_a_flutter_app(), a_tex_file_is_a_tex_project_and_beats_tooling_manifests(), actmake_toml_declares_a_document_and_beats_every_inference(), an_executable_device_hook_makes_an_app_and_wins_over_dioxus() (+22 more)

### Community 27 - "deploy/native.rs"
Cohesion: 0.10
Nodes (27): choice_name(), confirm(), deploy_one(), Opts, run(), clear(), deploy(), flutter_extra() (+19 more)

### Community 28 - "sync_tests.rs"
Cohesion: 0.16
Nodes (30): behind(), DEFAULT_BRANCHES, git(), Outcome, Skipped, Synced, Skip, DefaultBranch (+22 more)

### Community 29 - "need_tests.rs"
Cohesion: 0.12
Nodes (22): ActitTools, check(), describe(), ExistingTools, Reuse, reuse_of(), a_candidate_no_documentation_confirms_never_stops_the_creation(), a_confirmed_candidate_still_stops_the_creation() (+14 more)

### Community 30 - "brew_beta_formula_tests.rs"
Cohesion: 0.10
Nodes (28): beta_file_name(), beta_formula(), beta_line(), class_name(), formula_name(), a_beta_formula_is_not_made_into_a_beta_again(), a_bump_leaves_every_other_line_as_it_was(), a_bump_sets_the_url_the_version_and_the_checksum() (+20 more)

### Community 31 - "native_tests.rs"
Cohesion: 0.19
Nodes (29): a_beta_homebrew_deploy_without_a_hosted_url_or_dmg_skips_the_plain_build_and_checks_the_tap_first(), a_build_that_left_no_artifact_is_named(), a_failed_build_publishes_nothing(), a_failing_archive_or_export_stops_mas_before_the_upload(), a_linux_beta_with_a_tarball_goes_to_the_homebrew_beta_not_to_snap(), a_linux_prod_deploy_ignores_the_tarball_and_stays_on_snap(), a_prod_homebrew_deploy_still_builds_then_bumps_a_hosted_url(), a_windows_beta_with_an_msix_goes_to_the_github_beta_not_to_the_store() (+21 more)

### Community 32 - "Cmd"
Cohesion: 0.06
Nodes (34): Cmd, Actautoma, Actit, Actname, Apply, Audit, Check, Clean (+26 more)

### Community 33 - "registry/file_tests.rs"
Cohesion: 0.11
Nodes (26): add(), Added, AlreadyListed, New, a_name_longer_than_30_is_not_truncated(), add_appends_a_row_and_keeps_the_others(), add_of_a_row_already_there_changes_nothing_and_says_so(), add_refuses_a_name_listed_at_another_path() (+18 more)

### Community 34 - "run/exec_tests.rs"
Cohesion: 0.24
Nodes (28): a_cargo_verb_wins_over_a_melos_script_and_forwards_the_arguments(), a_failing_command_propagates_its_own_exit_code(), a_heavy_makefile_target_waits_for_a_queue_slot(), a_heavy_target_keeps_its_args_variable_inside_the_queue(), a_makefile_target_runs_make_in_the_directory(), a_makefile_target_wins_over_a_melos_script_of_the_same_name(), a_melos_script_runs_through_melos_in_the_directory(), a_program_that_cannot_start_is_an_error_not_an_exit_code() (+20 more)

### Community 35 - "license_tests.rs"
Cohesion: 0.12
Nodes (27): doctor_line(), FAMILIES, file(), Kind, kind(), None, Open, Other (+19 more)

### Community 36 - "deploy_cli.rs"
Cohesion: 0.19
Nodes (25): a_failing_tool_fails_the_command_and_names_the_target_and_the_program(), a_missing_wrangler_says_how_to_install_it(), a_path_that_is_not_a_directory_is_refused(), a_wrangler_that_is_not_an_executable_file_does_not_count(), all_plans_the_seven_targets_on_a_dry_run(), all_reports_every_failing_target_and_exits_1(), an_invalid_env_or_target_exits_1_naming_the_value(), android_reaches_the_uploader_with_package_and_service_account_in_its_environment() (+17 more)

### Community 37 - "brew_release_tests.rs"
Cohesion: 0.20
Nodes (28): a_beta_is_a_prerelease_then_a_bump_then_a_commit(), a_build_number_that_is_not_a_number_is_refused(), a_failing_bump_stops_before_the_commit(), a_failing_release_stops_before_the_bump_and_the_commit(), a_failing_stable_release_stops_before_the_bump(), a_missing_dmg_is_named_before_anything(), an_existing_beta_cask_is_left_as_it_is(), an_unreadable_commit_count_is_named() (+20 more)

### Community 38 - "new_tests.rs"
Cohesion: 0.17
Nodes (25): exclude_worktrees(), a_missing_exclude_file_gets_the_line(), an_equivalent_line_already_there_is_enough(), an_unwritable_exclude_is_an_error_naming_it(), existing_lines_are_kept_and_a_missing_final_newline_is_added(), info(), lines(), the_line_is_written_once_whatever_the_number_of_calls() (+17 more)

### Community 39 - "pr_cli.rs"
Cohesion: 0.22
Nodes (25): a_bad_argument_is_a_usage_error_with_exit_2(), a_conflicting_pr_fails_with_exit_1_and_is_not_merged(), a_missing_gh_fails_loudly_and_merges_nothing(), actinstall_log(), an_invalid_wait_variable_fails_loudly(), an_unknown_mergeability_is_retried_then_refused(), commit(), create_from_main_is_refused() (+17 more)

### Community 40 - "warn"
Cohesion: 0.16
Nodes (25): warn(), a_failing_direnv_status_warns_with_the_reason(), a_failing_node_version_is_a_failure(), a_failing_python_version_is_a_failure(), an_empty_nvmrc_is_a_warning(), an_empty_tool_versions_counts_zero_not_a_doubled_zero(), dir(), direnv_missing_warns() (+17 more)

### Community 41 - "live.rs"
Cohesion: 0.21
Nodes (25): a_dangling_symlink_is_refused_as_taken_and_left_alone(), a_domain_actname_does_not_know_fails_loudly(), a_dotfiles_project_command_that_succeeds_is_forwarded_with_its_output(), a_generated_name_dry_run_prints_one_free_act_name(), a_missing_root_or_a_file_as_root_fails_loudly_and_creates_nothing(), a_relative_root_works(), a_taken_name_is_refused_and_nothing_is_created(), an_invalid_github_token_fails_loudly_and_creates_nothing() (+17 more)

### Community 42 - "Finding"
Cohesion: 0.19
Nodes (22): husky(), lfs(), read(), fail(), Finding, Host, ok(), run_all() (+14 more)

### Community 43 - "Channel"
Cohesion: 0.10
Nodes (18): beta_cask(), beta_line(), beta_version(), cask_name(), a_beta_cask_is_not_made_into_a_beta_again(), a_desc_that_is_not_a_plain_quoted_string_is_left_as_it_is(), a_pubspec_build_suffix_is_dropped(), a_text_that_is_not_a_cask_is_refused_by_name() (+10 more)

### Community 44 - "edit_tests.rs"
Cohesion: 0.20
Nodes (23): a_broken_workspace_fails_before_anything_is_touched(), a_broken_workspace_stops_a_clone_before_it_starts(), a_failing_clone_fails_and_the_workspace_is_unchanged(), a_failing_scaffold_fails_and_the_workspace_is_unchanged(), a_leftover_tmp_file_is_not_left_behind(), adopt(), adopting_a_listed_path_is_a_no_op(), adopting_a_missing_directory_is_refused_and_the_file_untouched() (+15 more)

### Community 45 - "doctor/command.rs"
Cohesion: 0.11
Nodes (16): run(), run_to(), command(), cutoff(), cutoff_at(), STALE_DAYS, the_cutoff_is_thirty_days_before_now(), the_real_cutoff_is_in_the_past_and_well_formed() (+8 more)

### Community 46 - "workspace/file_tests.rs"
Cohesion: 0.15
Nodes (17): find(), a_null_name_falls_back_to_the_path(), add_appends_in_order_with_two_space_indent_and_a_final_newline(), add_creates_the_folders_array_when_missing(), add_keeps_other_keys_in_their_order(), find_climbs_to_an_ancestor(), find_ignores_a_directory_named_like_a_workspace_and_other_files(), find_returns_the_workspace_of_the_directory_itself() (+9 more)

### Community 47 - "stores_tests.rs"
Cohesion: 0.20
Nodes (20): pubspec_version(), a_failing_venv_or_pip_is_an_error(), a_missing_or_non_executable_venv_is_provisioned_and_said_on_stderr(), an_application_id_needs_a_separator_and_a_non_empty_value(), an_executable_managed_venv_is_reused_without_provisioning(), an_unreadable_pubspec_or_android_folder_is_an_error_not_an_absent_value(), DEFAULT_SCRIPTS, ok() (+12 more)

### Community 48 - "deploy/run_tests.rs"
Cohesion: 0.26
Nodes (21): a_confirmed_deploy_asks_with_the_target_env_and_path_then_runs(), a_path_that_is_not_a_directory_is_refused(), all_goes_on_after_a_failure_reports_each_and_fails_at_the_end(), all_plans_every_target_in_order_on_a_dry_run(), all_succeeds_when_only_some_targets_are_in_play_and_none_fail(), anything_else_aborts_and_runs_nothing(), go(), mobile_goes_on_after_a_failure_and_names_every_failed_target() (+13 more)

### Community 49 - "workspace_cli.rs"
Cohesion: 0.21
Nodes (18): a_broken_workspace_fails_loudly_on_every_subcommand(), a_missing_git_fails_loudly_for_status_and_push(), add_adopts_a_directory_then_remove_forgets_it(), add_clone_and_init_are_mutually_exclusive(), add_clone_clones_and_lists(), add_init_of_an_unknown_type_fails_and_changes_nothing(), add_init_scaffolds_from_the_templates_and_lists(), add_of_a_missing_directory_fails_and_remove_of_an_unlisted_one_too() (+10 more)

### Community 50 - "resolve_tests.rs"
Cohesion: 0.14
Nodes (20): enrolled(), known_secret(), Status, status(), InDotfiles, InEnv, Missing, a_known_variable_with_an_enrolled_secret_is_in_dotfiles() (+12 more)

### Community 51 - "push/run_tests.rs"
Cohesion: 0.21
Nodes (19): a_failed_push_is_counted_reported_and_fails_the_run(), a_missing_directory_fails_loudly(), an_error_state_is_never_pushed_and_is_warned_about(), commit(), dry_run_reports_candidates_and_pushes_nothing(), git(), go(), mkrepo() (+11 more)

### Community 52 - "web_tests.rs"
Cohesion: 0.19
Nodes (19): branch(), resolve_dir(), a_failing_wrangler_is_an_error(), a_file_named_like_a_candidate_is_not_a_build_dir(), a_missing_wrangler_is_refused_with_the_install_hint_before_anything(), an_explicit_project_name_wins(), deploy_runs_wrangler_with_the_project_directory_name_by_default(), dry_run_prints_the_command_and_runs_nothing() (+11 more)

### Community 53 - "install_cli.rs"
Cohesion: 0.19
Nodes (17): a_dirty_tree_is_refused_before_compiling(), a_failing_install_exits_1_and_confirms_nothing(), a_missing_value_after_bin_is_a_usage_error(), a_workspace_member_is_installed_from_its_directory(), ACTQUEUE, an_unknown_package_fails_before_compiling(), an_unknown_project_is_named(), CARGO (+9 more)

### Community 54 - "sync_cli.rs"
Cohesion: 0.32
Nodes (19): a_clean_checked_out_branch_that_is_behind_is_pulled(), a_dirty_checked_out_branch_that_is_behind_is_reported_not_pulled(), a_diverged_branch_is_reported_and_fails_the_run_but_the_rest_is_settled(), commit(), dry_run_prints_the_six_steps_and_changes_nothing(), Fx, fx(), git() (+11 more)

### Community 55 - "message"
Cohesion: 0.25
Nodes (18): a_beta_without_a_dmg_builds_it_then_publishes_it(), a_brew_root_without_casks_or_formulae_is_refused(), a_failing_updater_is_an_error(), a_formula_folder_alone_is_enough(), a_missing_hosted_url_is_named_before_anything(), an_unresolvable_version_is_named(), bare(), go() (+10 more)

### Community 56 - "release_cli.rs"
Cohesion: 0.25
Nodes (17): a_failing_profile_is_said_and_the_script_still_runs(), a_path_that_is_not_a_directory_and_a_flag_without_value_exit_1(), a_python_script_runs_under_python3(), a_quiet_profile_prints_nothing(), a_script_option_replaces_the_convention(), err(), Fx, fx() (+9 more)

### Community 57 - "main.rs"
Cohesion: 0.09
Nodes (3): Cli, SkillsCmd, Link

### Community 58 - "asc_tests.rs"
Cohesion: 0.18
Nodes (16): a_failed_submission_is_an_error(), a_failed_upload_is_an_error_and_prod_does_not_submit(), ALTOOL, go(), KEYS, missing_credentials_are_named_and_nothing_runs(), msg(), ok() (+8 more)

### Community 59 - "brew_linux_tests.rs"
Cohesion: 0.28
Nodes (18): a_missing_tarball_is_named_before_anything(), a_new_beta_is_a_prerelease_carrying_the_tarball(), a_release_already_made_for_the_tag_gets_the_tarball_uploaded(), a_tarball_that_cannot_be_hashed_is_not_released(), Case, case(), fake(), go() (+10 more)

### Community 60 - "github_tests.rs"
Cohesion: 0.30
Nodes (18): a_failing_ci_query_shows_a_question_mark_and_warns(), a_failing_pr_query_shows_a_question_mark_and_warns(), a_failing_repo_query_falls_back_to_main_and_warns(), a_missing_platform_tool_is_said_and_nothing_else_is_asked(), a_pr_updated_exactly_at_the_cutoff_is_not_stale(), an_unset_origin_is_quiet_but_any_other_git_failure_warns(), another_host_is_named_and_not_queried(), CUTOFF (+10 more)

### Community 61 - "setup_tests.rs"
Cohesion: 0.22
Nodes (16): a_missing_tool_is_found_before_anything_is_created(), a_platform_failure_surfaces_and_keeps_the_local_scaffold(), existing_target_even_a_dangling_symlink_is_refused(), Fake, fake(), full_sequence_matches_dotfiles_project_setup(), git_failure_aborts_before_the_platform_creates_anything(), missing_args_are_refused() (+8 more)

### Community 62 - "push_tests.rs"
Cohesion: 0.29
Nodes (14): a_broken_workspace_fails_before_any_push(), a_failing_push_is_indented_counted_and_fails_the_command(), a_folder_ahead_is_pushed_and_reported(), an_empty_workspace_pushes_nothing_and_succeeds(), an_unclassifiable_folder_is_reported_and_fails_the_command(), commit(), dry_run_reports_and_pushes_nothing(), every_other_state_is_listed_and_counted_as_skipped() (+6 more)

### Community 63 - "run_cli.rs"
Cohesion: 0.21
Nodes (15): a_makefile_target_by_registered_name_runs_make_and_shows_its_output(), a_missing_tool_is_a_loud_error(), an_unknown_project_is_named(), an_unknown_verb_fails_with_one_and_lists_the_available_ones(), cargo_runs_in_the_project_directory_with_its_arguments(), err(), Fx, fx() (+7 more)

### Community 64 - "diag/git_tests.rs"
Cohesion: 0.27
Nodes (18): precommit(), submodules(), a_failing_submodule_status_is_a_failure_not_zero_submodules(), an_unreadable_package_json_is_an_error(), hook(), husky_declared_with_hooks_is_ok_without_them_a_warning(), husky_needs_package_json_declaring_it(), initialised_submodules_are_counted() (+10 more)

### Community 65 - "run/run_tests.rs"
Cohesion: 0.23
Nodes (14): a_directory_path_runs_the_verb(), a_failing_verb_keeps_its_exit_code_and_listing_warnings_are_prefixed(), a_project_with_no_verb_at_all_is_an_error(), a_registered_name_resolves_and_a_directory_wins_over_a_name(), a_registered_path_that_is_gone_says_so(), an_unknown_name_says_how_to_list_the_projects(), an_unknown_verb_in_a_project_without_verbs_lists_none(), an_unknown_verb_is_reported_with_the_available_ones_and_fails_with_one() (+6 more)

### Community 66 - "registry_cli.rs"
Cohesion: 0.25
Nodes (15): a_malformed_registry_fails_every_command_loudly(), err(), Fx, fx(), list_with_no_registry_says_how_to_create_it_and_succeeds(), mkrepo(), ok(), out() (+7 more)

### Community 67 - "verbs_tests.rs"
Cohesion: 0.17
Nodes (12): a_close_failure_reaches_the_caller_and_prints_nothing(), a_retarget_failure_reaches_the_caller_and_prints_nothing(), an_empty_list_says_so(), close_passes_the_comment_and_says_so(), list_prints_one_line_per_pr(), ok(), retarget_edits_the_base_and_says_so(), summary() (+4 more)

### Community 68 - "snap_tests.rs"
Cohesion: 0.23
Nodes (15): a_failing_upload_is_an_error(), a_missing_snap_asks_for_a_pack(), a_missing_snapcraft_is_refused_first(), actesskey_answers_first_and_dotfiles_is_not_asked(), CRED, credentials_come_from_the_secret_store_when_the_environment_has_none(), dotfiles_answers_while_actesskey_is_absent_or_has_no_such_secret(), go() (+7 more)

### Community 69 - "install/run_tests.rs"
Cohesion: 0.34
Nodes (14): a_dirty_project_is_refused_before_anything_is_compiled(), a_failing_install_is_an_error_naming_the_project_and_confirms_nothing(), a_failing_metadata_is_an_error_naming_the_project(), a_package_is_installed_from_its_member_directory_and_named_in_the_confirmation(), an_unknown_package_fails_before_compiling(), force_is_passed_after_bin(), fx(), go() (+6 more)

### Community 70 - "build_cli.rs"
Cohesion: 0.28
Nodes (15): a_crate_builds_through_the_heavy_queue_in_release(), a_failing_pass_fails_the_command_naming_the_program(), a_flutter_app_builds_for_the_target_given(), a_flutter_app_without_a_target_is_a_usage_error(), a_markdown_project_declared_in_actmake_toml_builds_through_pandoc_then_the_browser(), a_project_without_an_engine_is_refused_naming_its_kind(), build_runs_pdflatex_three_times_in_the_project_folder(), calls() (+7 more)

### Community 71 - "push_cli.rs"
Cohesion: 0.27
Nodes (15): a_directory_without_repositories_fails_loudly(), a_missing_directory_fails_loudly(), a_rejected_push_fails_the_command_and_names_the_repository(), ahead(), an_empty_stdin_without_yes_never_pushes(), answering_y_on_stdin_pushes(), dry_run_shows_the_plan_and_leaves_the_remote_alone(), err() (+7 more)

### Community 72 - "rename_cli.rs"
Cohesion: 0.31
Nodes (12): a_bare_name_takes_its_owner_from_the_origin_of_the_registered_folder(), a_bare_unregistered_name_is_refused_naming_it(), a_dry_run_prints_the_renames_and_changes_nothing(), a_local_only_rename_moves_the_folder_and_fixes_every_reference(), a_rename_failing_after_the_folder_moved_still_moves_the_registry_row(), an_existing_target_folder_is_refused_before_any_change(), an_unregistered_repository_without_dir_fails_and_names_the_flag(), git() (+4 more)

### Community 73 - "scaffold_cli.rs"
Cohesion: 0.31
Nodes (15): a_path_argument_and_a_missing_path_are_honoured(), apply_diff_shows_the_change_and_writes_nothing(), apply_in_a_git_repository_installs_the_hook_that_check_then_finds(), apply_skips_edited_files_unless_forced(), check_on_an_empty_project_without_type_fails_and_names_the_flag(), check_then_apply_then_check_goes_from_missing_to_ok(), err(), force_and_diff_are_mutually_exclusive() (+7 more)

### Community 74 - "secrets_tests.rs"
Cohesion: 0.20
Nodes (14): Mode, Staged, Unpushed, scan(), a_clean_staged_file_passes(), a_commit_already_on_a_remote_is_not_scanned_again(), a_missing_gitleaks_is_an_error_naming_it_never_a_pass(), a_staged_secret_is_refused_and_the_message_names_the_scan() (+6 more)

### Community 75 - "pin/run_tests.rs"
Cohesion: 0.26
Nodes (14): A, a_failing_lock_refresh_fails_loudly_naming_the_repo(), a_rev_rewrites_every_repo_and_refreshes_each_lock(), agreeing_repos_are_listed_and_succeed(), an_invalid_rev_is_refused_before_anything_is_written(), B, Cargo, cargo() (+6 more)

### Community 76 - "release/run_tests.rs"
Cohesion: 0.30
Nodes (14): a_failing_audit_aborts_with_its_reason_and_never_launches(), a_launch_that_fails_is_returned(), a_missing_directory_fails_before_anything_else(), a_passing_audit_prints_its_report_and_a_blank_line_then_launches(), an_unrunnable_script_fails_without_launching(), go(), no_script_fails_without_launching(), ok() (+6 more)

### Community 77 - "doctor_cli.rs"
Cohesion: 0.26
Nodes (12): a_missing_variable_fails_with_exit_1_after_the_whole_report(), a_path_that_is_not_a_directory_fails_before_any_report(), a_repository_without_origin_says_so(), err(), Fx, fx(), GH, git() (+4 more)

### Community 78 - "store_page_tests.rs"
Cohesion: 0.26
Nodes (13): a_failing_uploader_is_an_error(), android_needs_a_package_then_a_service_account(), android_pushes_the_play_listing_with_package_and_account(), dry_run_prints_the_push_and_runs_nothing(), go(), ios_needs_the_bundle_id(), ios_pushes_the_app_store_page_through_asc_upload_without_submitting(), ok() (+5 more)

### Community 79 - "doctor/git_tests.rs"
Cohesion: 0.29
Nodes (13): a_clean_tree_counts_zero_and_blank_lines_are_not_changes(), a_counting_failure_is_an_error_not_a_zero(), a_directory_that_is_not_a_repository_says_so(), a_non_numeric_count_is_an_error(), a_status_failure_is_an_error_not_a_zero(), a_tracking_repository_reports_everything(), an_unborn_branch_is_detached_and_a_repository_without_commit_has_none(), base() (+5 more)

### Community 80 - "prompt.rs"
Cohesion: 0.21
Nodes (12): a_read_error_surfaces(), a_write_error_surfaces(), an_unknown_answer_is_returned_for_the_caller_to_refuse(), ask(), ask_with(), Broken, empty_answer_eof_and_blank_all_fail_naming_the_types(), FullDisk (+4 more)

### Community 81 - "audit_cli.rs"
Cohesion: 0.28
Nodes (12): a_missing_variable_fails_with_exit_1_after_the_report(), a_path_that_is_not_a_directory_fails_loudly(), a_tool_on_path_turns_the_warning_into_ok(), an_empty_but_set_variable_counts_as_in_env(), err(), everything_fulfilled_exits_0(), findings_come_from_the_tools_on_path(), Fx (+4 more)

### Community 82 - "complete_cli.rs"
Cohesion: 0.29
Nodes (13): a_folder_of_no_known_kind_is_refused_for_run_not_guessed(), a_project_that_is_not_an_app_is_refused_for_run_naming_its_kind(), an_unknown_device_fails_and_lists_the_available_ones(), an_unknown_shell_is_refused(), complete_offers_registered_names_then_verbs_then_devices(), completions_zsh_calls_complete_and_uses_fzf_when_present(), Fx, fx() (+5 more)

### Community 83 - "hook_secrets_cli.rs"
Cohesion: 0.27
Nodes (13): a_clean_commit_passes_the_installed_hook(), a_commit_with_a_secret_is_refused_by_the_installed_hook(), a_dry_run_says_what_it_would_write_and_writes_nothing(), a_push_carrying_a_secret_is_refused_by_the_installed_hook(), a_real_install_says_it_wrote_and_a_second_one_says_unchanged(), bare_repo(), Fixture, fixture() (+5 more)

### Community 84 - "process"
Cohesion: 0.19
Nodes (9): run(), SHOWN, forge(), run_close(), run_create(), run_list(), run_merge(), run_retarget() (+1 more)

### Community 85 - "hook/command.rs"
Cohesion: 0.18
Nodes (12): run_detached(), run_install(), run_secrets(), run_sync(), detach(), log_path(), a_missing_binary_is_an_error_naming_it(), a_second_run_appends_to_the_log() (+4 more)

### Community 86 - "rename/plan_tests.rs"
Cohesion: 0.28
Nodes (13): a_bad_slug_or_new_name_is_refused(), a_registered_new_name_is_refused(), absent_reference_folders_are_skipped_with_a_warning(), an_explicit_dir_wins_over_the_registry(), an_unregistered_repository_without_dir_is_refused_never_taken_from_the_cwd(), build_ok(), every_present_folder_is_a_root_or_a_children_folder(), into_puts_the_renamed_folder_under_another_parent() (+5 more)

### Community 87 - "tests.rs"
Cohesion: 0.23
Nodes (13): fix(), Fixed, row(), tilde(), a_correct_path_changes_nothing(), a_path_outside_home_is_written_absolute(), a_row_the_registry_does_not_know_is_reported_and_left_alone(), a_stale_path_becomes_the_registry_path_written_with_a_tilde() (+5 more)

### Community 88 - "parc_tests.rs"
Cohesion: 0.29
Nodes (14): follow(), move_target(), a_dry_run_moves_nothing(), a_failing_actparc_is_a_warning_with_its_reason(), a_missing_actparc_is_silent(), a_move_lands_in_the_parent_under_its_own_name(), an_absolute_dir_and_other_flags_after_into_are_read(), an_actparc_that_cannot_run_is_a_warning_not_silence() (+6 more)

### Community 89 - "settle_tests.rs"
Cohesion: 0.38
Nodes (13): a_clean_rename_of_an_unregistered_name_warns_and_writes_nothing(), a_clean_rename_whose_registry_cannot_be_written_says_everything_else_was_renamed(), a_clean_rename_writes_the_moved_row_and_says_nothing(), a_failure_after_the_folder_moved_writes_the_moved_row_and_still_fails(), a_failure_before_the_folder_moved_leaves_the_registry_alone(), a_failure_for_an_unregistered_name_writes_nothing(), a_failure_whose_registry_cannot_be_written_names_both_failures(), a_failure_with_the_folder_under_both_names_leaves_the_registry_alone() (+5 more)

### Community 90 - "windows_beta_tests.rs"
Cohesion: 0.31
Nodes (10): a_missing_msix_is_named_before_anything(), a_new_beta_is_a_prerelease_carrying_the_msix_named_after_its_version(), a_release_already_made_for_the_tag_gets_the_msix_uploaded(), an_unreadable_commit_count_is_named_and_nothing_is_released(), fake(), go_env(), ok(), prod_is_refused_because_this_publishes_the_beta_only() (+2 more)

### Community 91 - "play_tests.rs"
Cohesion: 0.28
Nodes (11): a_failing_uploader_is_an_error(), a_missing_service_account_says_how_to_get_it(), an_unresolvable_package_is_named(), Fx, fx(), go(), ok(), prod_uploads_to_production_with_the_package_and_account_in_the_environment() (+3 more)

### Community 92 - "doctor/run_tests.rs"
Cohesion: 0.37
Nodes (13): a_failing_section_is_shown_in_place_and_the_others_still_run(), an_audit_that_finds_a_problem_prints_its_report_then_fails_with_its_message(), Audit, clean_audit(), every_problem_is_named_in_the_final_error(), forge(), github_warnings_go_to_stderr_as_warn_lines(), go() (+5 more)

### Community 93 - "line_tests.rs"
Cohesion: 0.28
Nodes (11): HOOK, line(), a_folder_that_is_not_a_repository_is_skipped_with_a_reason(), a_second_apply_reports_ok_and_changes_nothing(), another_hook_is_kept_and_reported_loudly(), apply_writes_the_hook_and_says_so(), check_reports_missing_and_writes_nothing(), diff_says_it_would_write_and_writes_nothing() (+3 more)

### Community 94 - "registry/command.rs"
Cohesion: 0.22
Nodes (11): registry(), run_list(), run_scan(), run_status(), status_json(), Entry, find(), list() (+3 more)

### Community 95 - "release/mod.rs"
Cohesion: 0.20
Nodes (8): Exec, argv(), Launch, SNIPPET, Audit, Ports, run(), command()

### Community 96 - "audit/run_tests.rs"
Cohesion: 0.30
Nodes (10): a_failed_check_fails_the_audit(), a_missing_variable_prints_the_report_then_fails(), an_empty_project_audits_clean(), an_unreadable_directory_is_a_warn_line_on_stderr(), an_unreadable_root_is_an_error(), both_problems_are_named(), go(), ok() (+2 more)

### Community 97 - "artifact"
Cohesion: 0.30
Nodes (12): artifact(), deep(), first(), matching(), a_wildcard_level_without_the_rest_of_the_path_does_not_match(), deep_finds_a_file_by_extension_anywhere_under_the_folder(), deep_prefers_a_file_of_the_folder_over_a_nested_one_and_ignores_directories_named_like_it(), every_target_finds_its_artifact_at_its_documented_place() (+4 more)

### Community 98 - "script_tests.rs"
Cohesion: 0.37
Nodes (12): resolve(), a_file_that_is_neither_known_nor_executable_is_refused_naming_it(), an_override_that_does_not_exist_is_the_same_error_not_a_silent_fallback(), an_override_wins_and_a_relative_one_is_taken_from_the_target(), an_unreadable_convention_is_not_found(), any_other_executable_runs_itself(), no_script_says_where_it_looked_and_how_to_override(), ok() (+4 more)

### Community 99 - "reconciled"
Cohesion: 0.29
Nodes (9): reconciled(), renamed(), a_folder_present_under_both_names_leaves_the_row(), a_rename_that_failed_after_moving_the_folder_still_moves_the_row(), a_rename_that_failed_before_moving_the_folder_leaves_the_row(), e(), no_row_with_that_name_is_none(), only_the_named_row_changes() (+1 more)

### Community 100 - "pr_verbs_cli.rs"
Cohesion: 0.31
Nodes (10): a_gh_failure_exits_non_zero_and_names_it(), Fx, fx(), GH, list_defaults_to_open_and_takes_a_state(), ok(), out(), retarget_and_close_edit_the_pr() (+2 more)

### Community 101 - "orchestrate.rs"
Cohesion: 0.27
Nodes (9): actautoma(), actit(), actname(), actautoma_dry_run_lists_the_renames_and_changes_nothing(), actname_generates_names_in_process(), an_actit_failure_is_an_error_not_a_verdict(), an_actname_error_keeps_its_message(), args() (+1 more)

### Community 102 - "deploy/command.rs"
Cohesion: 0.23
Nodes (5): Args, command(), command_line(), describe(), Process

### Community 103 - "audit/report_tests.rs"
Cohesion: 0.26
Nodes (9): a_long_variable_name_still_gets_one_space_before_the_status(), an_empty_audit_says_so_and_prints_no_table(), by_name(), draw(), findings_get_their_own_table_and_counts(), no_findings_prints_no_findings_table(), r(), the_tally_is_failing_only_for_missing_or_fail() (+1 more)

### Community 104 - "pipeline.rs"
Cohesion: 0.25
Nodes (10): project(), Query, choose(), Dotfiles, NewOpts, run(), Scaffold, Source (+2 more)

### Community 105 - "command_tests.rs"
Cohesion: 0.31
Nodes (9): a_file_that_is_already_right_passes_the_check(), a_missing_file_is_an_error_naming_it(), bad(), checking_a_stale_file_fails_naming_the_rows_and_writes_nothing(), entries(), file(), ok(), STALE (+1 more)

### Community 106 - "args_tests.rs"
Cohesion: 0.27
Nodes (10): a_double_dash_stops_our_parsing_and_is_dropped(), a_flag_without_a_value_is_an_error_naming_it(), a_positional_stops_our_parsing(), an_unknown_flag_and_everything_after_it_is_forwarded(), args(), help_is_recognised_as_flag_or_word_but_only_before_the_script_arguments(), our_flags_are_read_in_any_order(), run() (+2 more)

### Community 107 - "branch_cli.rs"
Cohesion: 0.36
Nodes (9): dry_run_changes_nothing(), git(), invalid_name_is_rejected_before_any_change(), missing_branch_fails_with_its_name(), ok(), rename(), renames_locally_and_warns_about_references(), repo_on_master() (+1 more)

### Community 108 - "clean_cli.rs"
Cohesion: 0.32
Nodes (9): branches(), clean(), clean_dry_run_changes_nothing(), clean_removes_a_merged_branch_and_its_worktree(), git(), merged_branch(), ok(), some() (+1 more)

### Community 109 - "cli.rs"
Cohesion: 0.35
Nodes (12): a_missing_home_is_reported_by_name_with_the_default_root(), github_limits_are_enforced_before_any_network_call(), help_and_version_exit_0(), invalid_names_fail_before_any_network_or_file_work(), name_and_generation_flags_are_mutually_exclusive(), new_needs_a_name_or_a_prefix_and_domain(), new_without_a_type_asks_on_stdin_and_fails_on_an_empty_answer(), no_arguments_prints_usage_and_exits_2() (+4 more)

### Community 111 - "complete.rs"
Cohesion: 0.36
Nodes (11): a_failing_device_listing_is_an_error_not_an_empty_offer(), after_a_project_the_verbs_are_offered(), after_run_or_install_the_devices_are_offered_and_filtered(), candidates(), devices_are_not_listed_until_asked(), entries(), fleet(), got() (+3 more)

### Community 112 - "parc_cli.rs"
Cohesion: 0.41
Nodes (9): a_dry_run_move_does_not_call_actparc(), a_failing_actparc_warns_and_the_move_still_succeeds(), fake(), logging(), move_tells_actparc_the_old_and_the_new_folder(), ok(), rename_tells_actparc_the_old_and_the_new_folder(), run() (+1 more)

### Community 113 - "request.rs"
Cohesion: 0.35
Nodes (9): a_device_and_release_are_read(), a_second_device_or_an_unknown_flag_is_refused(), an_unknown_verb_names_the_command_typed(), install_without_a_device_lists_them(), is_device_request(), only_name_then_run_or_install_is_ours(), parse(), Request (+1 more)

### Community 114 - "rename/command.rs"
Cohesion: 0.26
Nodes (6): follow_and_warn(), env(), machine(), origin_url(), report(), run()

### Community 115 - "msstore_tests.rs"
Cohesion: 0.32
Nodes (7): a_failing_publish_is_an_error(), a_missing_msix_says_how_to_package(), a_missing_msstore_is_refused_first(), go(), ok(), prod_publishes_to_production_and_test_to_flight(), project()

### Community 116 - "install_all_tests.rs"
Cohesion: 0.32
Nodes (8): a_dry_run_writes_none_of_the_three(), another_pre_push_hook_is_kept_and_named_while_the_others_are_written(), every_foreign_hook_is_named_in_one_error(), installing_all_twice_changes_nothing(), repo(), the_three_hooks_are_written_executable(), hooks_dir(), install_all()

### Community 117 - "install"
Cohesion: 0.36
Nodes (10): install(), a_dry_run_writes_nothing(), a_folder_that_is_not_a_repository_is_an_error(), an_unreadable_hook_path_is_an_error_not_a_missing_hook(), another_post_commit_hook_is_never_overwritten(), core_hooks_path_is_honoured(), installing_twice_changes_nothing(), mode() (+2 more)

### Community 118 - "PrCmd"
Cohesion: 0.17
Nodes (12): PrCmd, Close, Create, List, Merge, Retarget, View, PrStateArg (+4 more)

### Community 119 - "dirty_tests.rs"
Cohesion: 0.30
Nodes (11): ensure_clean(), git(), git_dirty_trees(), a_dirty_tree_is_refused_and_named(), a_failing_check_propagates(), a_folder_that_is_not_git_is_not_dirty(), allow_dirty_skips_the_check(), clean_roots_pass() (+3 more)

### Community 120 - "slug.rs"
Cohesion: 0.45
Nodes (10): a_bare_name_takes_the_owner_of_its_origin(), a_failing_origin_read_propagates(), a_slug_with_an_owner_is_kept_as_typed(), an_origin_without_an_owner_is_an_error_not_a_guess(), an_unregistered_bare_name_is_refused_naming_it(), origin(), owner_of_url(), qualify() (+2 more)

### Community 122 - "which.rs"
Cohesion: 0.38
Nodes (7): a_non_executable_file_a_directory_and_a_missing_name_are_not_found(), an_executable_in_a_path_directory_is_found(), no_path_variable_finds_nothing(), ok(), on_path(), the_first_directory_may_miss_and_a_later_one_hit(), tool()

### Community 123 - "target_tests.rs"
Cohesion: 0.22
Nodes (3): an_invalid_env_names_the_value_and_the_choices(), an_invalid_target_lists_the_concrete_ones_then_all(), msg()

### Community 124 - "verbs.rs"
Cohesion: 0.40
Nodes (5): close(), list(), retarget(), state_word(), view()

### Community 125 - "rename/plan.rs"
Cohesion: 0.38
Nodes (7): build(), check_new(), Machine, Planned, present(), Request, split()

### Community 126 - "macos_export.rs"
Cohesion: 0.33
Nodes (7): ARCHIVE, EXPORT, export_app(), required(), the_app(), step(), strings()

### Community 127 - "workspace/command.rs"
Cohesion: 0.39
Nodes (7): command(), need_git(), run_list(), run_push(), run_remove(), run_status(), workspace_file()

### Community 129 - "audit/report.rs"
Cohesion: 0.56
Nodes (6): Ref, findings_table(), grouped(), render(), Tally, variables()

### Community 130 - "worktree_new_cli.rs"
Cohesion: 0.44
Nodes (5): a_base_that_does_not_exist_fails_and_names_it(), git(), it_prints_the_new_worktree_and_creates_it(), ok(), repo()

### Community 131 - "hook_cli.rs"
Cohesion: 0.36
Nodes (3): a_commit_on_a_branch_is_pushed_by_the_installed_hook(), git(), ok()

### Community 132 - "completions.rs"
Cohesion: 0.39
Nodes (7): a_failing_complete_is_reported_not_swallowed(), another_shell_is_refused_by_name(), BASH, each_shell_calls_complete_and_offers_fzf(), each_shell_registers_actrepo_only(), script(), ZSH

### Community 133 - "need_cli.rs"
Cohesion: 0.57
Nodes (6): a_need_whose_lookup_fails_stops_before_naming_and_names_the_indexer(), a_need_with_no_searchable_term_is_an_error_not_a_pass(), force_does_not_hide_a_failing_lookup(), force_without_need_is_refused_by_clap(), repo(), text()

### Community 134 - "actrepo"
Cohesion: 0.29
Nodes (6): actrepo, Checks, Contents, How it works, Install, Usage

### Community 135 - "Directive (owner, 2026-11-23; split changed 2026-11-25): `actautoma` handles every git and gh workflow"
Cohesion: 0.29
Nodes (6): Bulk case (owner, 2026-11-23): several pushes and several pulls at once, Central `.gitignore` (owner, 2026-11-24), Directive (owner, 2026-11-23; split changed 2026-11-25): `actautoma` handles every git and gh workflow, Order, Roadmap, Verbs missing today (found by shipping 30 PRs on 2026-11-22/23 with raw commands)

### Community 136 - "root_tests.rs"
Cohesion: 0.57
Nodes (6): expand(), a_missing_home_is_named_in_the_error(), home(), other_paths_are_untouched(), tilde_alone_and_tilde_slash_expand_to_home(), tilde_user_is_refused_rather_than_taken_literally()

### Community 138 - "Level"
Cohesion: 0.33
Nodes (4): Level, Fail, Ok, Warn

### Community 140 - "utc"
Cohesion: 0.47
Nodes (4): agrees_with_a_day_by_day_calendar(), before_the_epoch(), known_instants(), utc()

### Community 141 - "WsCmd"
Cohesion: 0.33
Nodes (6): WsCmd, Add, List, Push, Remove, Status

### Community 142 - "rename_isolation.rs"
Cohesion: 0.60
Nodes (3): every_test_running_rename_pins_the_dotfiles_root(), the_guard_flags_a_file_that_forgets_the_root(), unisolated()

### Community 144 - "HookCmd"
Cohesion: 0.40
Nodes (5): HookCmd, Install, Run, Secrets, Sync

### Community 145 - "actrepo"
Cohesion: 0.50
Nodes (3): actrepo, Commands to use, Limits

### Community 147 - "Installed"
Cohesion: 0.83
Nodes (4): Installed, Unchanged, Written, put()

### Community 148 - "WtCmd"
Cohesion: 0.50
Nodes (4): WtCmd, List, New, Prune

### Community 149 - "no_direct_gh.rs"
Cohesion: 0.83
Nodes (3): no_source_file_spawns_gh_directly(), sources(), spawns_gh()

## Knowledge Gaps
- **133 isolated node(s):** `actrepo`, `Ok`, `Warn`, `Fail`, `InEnv` (+128 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 653 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **24 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `path()` connect `path` to `Fake`, `audit/report.rs`, `rename`, `drive`, `targets_tests.rs`, `skills/plan_tests.rs`, `sync/exec_tests.rs`, `rows_tests.rs`, `after.rs`, `apply_tests.rs`, `scan_tests.rs`, `merge_tests.rs`, `scaffold/native.rs`, `pipeline_tests.rs`, `edit.rs`, `audit/refs_tests.rs`, `Ctx`, `rename_isolation.rs`, `run`, `quality_tests.rs`, `Env`, `check_tests.rs`, `registry/status_tests.rs`, `hook_cli.rs`, `workspace/status_tests.rs`, `create_tests.rs`, `detect_tests.rs`, `deploy/native.rs`, `sync_tests.rs`, `json_cli.rs`, `no_direct_gh.rs`, `native_tests.rs`, `registry/file_tests.rs`, `license_tests.rs`, `deploy_cli.rs`, `pr_cli.rs`, `live.rs`, `Finding`, `doctor/command.rs`, `deploy/run_tests.rs`, `workspace_cli.rs`, `resolve_tests.rs`, `push/run_tests.rs`, `install_cli.rs`, `sync_cli.rs`, `release_cli.rs`, `main.rs`, `run_cli.rs`, `registry_cli.rs`, `push_cli.rs`, `rename_cli.rs`, `scaffold_cli.rs`, `secrets_tests.rs`, `pin/run_tests.rs`, `worktree_new_cli.rs`, `doctor_cli.rs`, `store_page_tests.rs`, `audit_cli.rs`, `complete_cli.rs`, `hook_secrets_cli.rs`, `process`, `hook/command.rs`, `tests.rs`, `line_tests.rs`, `registry/command.rs`, `release/mod.rs`, `reconciled`, `orchestrate.rs`, `pipeline.rs`, `branch_cli.rs`, `clean_cli.rs`, `parc_cli.rs`, `rename/command.rs`, `slug.rs`, `rename/plan.rs`, `workspace/command.rs`?**
  _High betweenness centrality (0.184) - this node is a cross-community bridge._
- **Are the 8 inferred relationships involving `path()` (e.g. with `command()` and `complete()`) actually correct?**
  _`path()` has 8 INFERRED edges - model-reasoned connections that need verification._
- **What connects `actrepo`, `Ok`, `Warn` to the rest of the system?**
  _133 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `drive` be split into smaller, more focused modules?**
  _Cohesion score 0.05792759051186017 - nodes in this community are weakly interconnected._
- **Why does `FakeForge` connect `FakeForge` to `rename`, `verbs_tests.rs`, `brew_release_tests.rs`, `merge_tests.rs`, `doctor/run_tests.rs`, `create_tests.rs`, `windows_beta_tests.rs`, `brew_linux_tests.rs`, `github_tests.rs`, `setup_tests.rs`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Are the 71 inferred relationships involving `message()` (e.g. with `a_missing_tarball_is_named_before_anything()` and `a_new_beta_is_a_prerelease_carrying_the_tarball()`) actually correct?**
  _`message()` has 71 INFERRED edges - model-reasoned connections that need verification._
- **Should `targets_tests.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06882716049382716 - nodes in this community are weakly interconnected._
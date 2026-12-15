# Roadmap

## Directive (owner, 2026-12-09): no `make`, no project shell script — everything ported to generic Rust

Every Makefile target and every `scripts/*.sh` / `*.py` of a project is ported,
progressively, to generic Rust in the OpenActe tools, so that any repository
gets the same verb, configured by a file of its own (like `actdevice.toml`),
not by a script. `actrepo run` dispatching to `make` is the transition, not the
end. Each port: tests first (failure paths included), strict clippy,
`cargo mutants` with no surviving mutant, parity with the shell version on the
same inputs; the Makefile target and its script are deleted only after every
caller (AGENTS.md, skills, CI, hooks) uses the new verb, in their own pull
request — the actcdi plan (its ROADMAP, slices 0-9) is the model.

### Inventory: `melos_apps` (76 targets, 43 `.sh`, 10 `.py`, 2026-12-09)

Home of each, by role (actautoma: workflows and release chains; actcdi: gates,
tests, CI; actdevice: devices and running an app; actmake: building an
artifact):

| Targets | Home | Already in Rust |
|---|---|---|
| `create-pr`, `merge-pr` | actautoma (`actrepo pr` aliases it) | yes, `actrepo pr` |
| `version_acteble` (marketing version from Conventional Commits) | actautoma, release chain | yes, `actautoma version` (actautoma #89, 2026-12-09) |
| `publish*`, `upload_*`, `release_homebrew*`, `acteble … publish` | actautoma, release chain (today `actrepo deploy`) | mostly, `actrepo deploy` |
| `check`, `check-strict`, `check-quick`, `check-ci`, `ci-local`, `format`, `format-check`, `fix`, `analyze-strict`, `lint-gate*`, `coverage-gate*`, `lint-hardcoded`, `bats`, `test`, `test-impacted`, `test-show`, `test-inventory`, `test-index-*`, `install-pre-commit`, `uninstall-pre-commit` | actcdi (selection with `test-index`) | partly, actcdi slices 1-6 |
| `acteble`, `actadmin`, `run_acteble*`, `install`, `clean-db*`, `kill-mobile`, `create_multi_emulators`, `create-all`, `list-*`, `clean-ios`, `clean-android`, `clean-all`, `script-create-*`, `script-launch-emulator`, `check-android-env`, `test_notifications`, `screenshots_acteble` | actdevice | run and install, `actdevice.toml` |
| `build_web`, `build_ios`, `build_macos`, `build_android`, `build_windows`, `build_homebrew`, `melos_bootstrap`, `melos_clean`, `melos_gen`, `melos_watch`, `buildrunner_acteble` | actmake | store builds, inside `actrepo deploy` |
| `i18n_generate`, `script-check-translations`, `script-add-missing-keys` | a repository's catalogue files and what is generated from them (owner, 2026-12-09): the check (missing keys, lost encoding, verbatim ICU patterns) is an actcdi gate; filling the missing keys, regenerating and propagating is an actautoma workflow | no |

### Order

1. `version_acteble`: done 2026-12-09, `actautoma version [--file MANIFEST]`
   (actautoma #89). Acteble's name stays `0.0.0` by the owner's choice
   (2026-12-09), so the verb is not run there.
2. The gates, following the actcdi roadmap (slices 7-9).
3. Devices: what `actdevice` does not cover yet.
4. Builds into `actmake`, then `actrepo deploy` calls it.
5. Translations: the actcdi gate, then the actautoma workflow.
6. Removal of the Makefile and the scripts, per target, after their callers.

## Directive (owner, 2026-12-04): `actrepo` is a wrapper and an API over `actautoma`

Every automated workflow is implemented in `actautoma`, test first, not only the
git and gh ones: ship, merge, clean up merged branches and worktrees with their
`origin` copies, resolve conflicts, propagate pins, release and publish chains.
`actrepo` keeps the life of a repository (`new`, `check`, `apply`, `license`,
`rename`, `scan`, the registry, `audit`, `doctor`) and may alias an `actautoma`
verb, but gets no new workflow logic. `actrepo clean` is an alias of
`actautoma clean` since 2026-12-04. `actrepo worktree prune` (and its use in
`actrepo pr`, `src/pr/after.rs`) stays until it too calls `actautoma clean`,
which also refreshes the installed binaries after a prune; that is its own pull
request.

## Directive (owner, 2026-11-23; split changed 2026-11-25): `actautoma` handles every git and gh workflow

Every workflow an agent or the owner runs with `git` or `gh` goes through
`actautoma`; raw `git` / `gh` stays only for what it lacks, and each such use
names the missing verb so it can be added to the `ROADMAP.md` of `actautoma`.

**Split decided by the owner, 2026-11-25 (replaces the proposed split of
2026-11-23):** every git and gh verb belongs to `actautoma`, because each one
is a step of a chain (commit, then gate, then push, then pull request, then
merge). That covers commit, push, pull, fetch, branches, worktrees and pull
requests, and the chains over them (ship, merge a stack, resolve conflicts,
report upstream, sync). `actrepo` keeps only the life of a repository: `new`,
`check`, `apply`, `license`, `docs-paths`, `rename-branch`, `rename`, `scan`,
`list`, the registry, `audit` and `doctor`. `actautoma` stays thin over `git`
and `gh`, with the strictness of the rest of the doctrine (no silent failure,
a refusal names what and why).

**Transition.** The git and gh verbs `actrepo` has today (`pr create`,
`pr merge`, `push`, `sync`, `worktree list|prune`, `status`) keep working until
`actautoma` has the same verb. Then each is deprecated in `actrepo` (alias that
names the new owner), every caller is migrated (`~/Source`, `~/machine`, the
Claude settings, hooks and docs), and the removal is its own pull request.
The table of missing verbs below moves to the `ROADMAP.md` of `actautoma`; the
"Owner" column of every row reads `actautoma` from now on.

### Verbs missing today (found by shipping 30 PRs on 2026-11-22/23 with raw commands)

`actrepo` has `pr create`, `pr merge`, `push` (a repository and its nested ones), `worktree list|prune`, `status`; it has no `commit` and no `pull`.
Used by hand instead:

| Raw command | Wanted verb | Owner |
|---|---|---|
| `git add PATH… && git commit -m …` (by pathspec, never a peer's file) | `actautoma commit --path P… -m …` (refuses a path that is not listed, keeps the session's attribution trailer, runs the pre-commit gate, never `--no-verify`) | actautoma |
| `git pull`, `git fetch && git merge --ff-only` | `actautoma pull` (fast-forward only; refuses when incoming files overlap a dirty file, naming it; never switches the branch of a checkout) | actautoma |
| `git push -u origin B` of one named branch from a worktree, the gate output kept, the result checked afterwards | `actautoma push --branch B` (today `actautoma push` takes a repository and its nested ones, clean tree only); the result is read back with `branch remote`, not from an exit code | actautoma |
| `git worktree add .worktrees/X -b BRANCH origin/main` | `actautoma worktree add BRANCH [--from origin/main]` | actautoma |
| `git fetch`, `git ls-remote --heads origin B` | `actautoma branch remote B` (is it pushed, at which sha) | actautoma |
| `git branch -d B`, `git worktree remove --force` (generated files only) | `actautoma worktree remove`, `actautoma branch delete --merged` | actautoma |
| `gh pr view N --json state,mergeable,baseRefName` | `actautoma pr view N` | actautoma |
| `gh pr list --state open --json …` | `actautoma pr list` | actautoma |
| `gh pr edit N --base main` | `actautoma pr retarget N --base main` | actautoma |
| `gh pr close N --comment …` | `actautoma pr close N [--comment]` | actautoma |
| `gh pr ready N` (`actautoma pr merge` fails with "still a draft" until then; found 2026-11-24 merging actparc #11, #12) | `actautoma pr ready N`, and `pr merge` naming `pr ready` in its draft error | actautoma |
| `git merge-tree --write-tree BASE HEAD` | `actautoma pr check N` (conflict dry run) | actautoma |
| merge `origin/main` in a detached worktree, fix, `git push origin HEAD:B` | `actautoma resolve-conflicts N` (worktree, merge, stop on conflict, push) | actautoma |
| push, `actrepo pr create` with the last subject, `actrepo pr merge --yes` (`ship.sh`) | `actautoma ship` (gates first, merge only where authorised) | actautoma |
| stacked PRs squash-merged: retarget the tip, dry run, merge, close the contained ones | `actautoma merge-stack` | actautoma |
| `gh issue create`, `gh search issues`, `gh repo fork` for a problem found upstream | `actautoma report-upstream` | actautoma |
| `actrepo pr merge` then restore a peer's checkout it switched to `main` | `actautoma pr merge --keep-checkout` (never switch a checkout that is not the merger's) | actautoma |

Known defects seen while shipping (to fix, test first): `actrepo pr merge`
switched peers' checkouts to `main`; it reports "PR merged, but the local
update is incomplete" when the worktree holds untracked generated files and
leaves the worktree behind (nothing says which file blocks it).

### Bulk case (owner, 2026-11-23): several pushes and several pulls at once

When 3 branches are ahead and 3 are behind (across repositories and worktrees), the tools settle all of them without a human sequencing each command.

- **`actrepo sync [--dry-run]`** (verb, actrepo; built 2026-11-23, see CONTEXT.md; the dirty-overlap refinement and the heavy-lane serialising of pushes remain): for every registered repository and worktree, compute ahead/behind per branch against its upstream, then act:
  - ahead only: push (pre-push gate runs; one slot at a time through the heavy lane; never the default branch of a non-`openacte` repository, never a force);
  - behind only: pull fast-forward only; a checkout that is not the caller's is never switched;
  - diverged: stop for that branch, report both counts and the first conflicting file; `actautoma resolve-conflicts` takes over;
  - dirty tree overlapping incoming files: skip, name the file.
- **Plan then act.** `--dry-run` prints the plan (one line per branch: repo, branch, `push n` / `pull n` / `diverged a/b` / `skip why`); the real run executes the same plan.
- **One failure never hides the others.** Every item is attempted, each outcome is read back (`branch remote`), one report line per item, exit non-zero when any item failed or was skipped.
- **`actautoma sync-all`** (workflow): `actrepo sync`, then for each diverged branch `resolve-conflicts`, then `ship` where merging is authorised. Own ADR before code.
- Tests first: a fixture with 3 ahead, 3 behind, 1 diverged, 1 dirty branch; a failing push must leave the pulls done and the exit code non-zero.

### Central `.gitignore` (owner, 2026-11-24)

`actrepo apply` skips an existing file, so a shared ignore rule never reaches a repository that already has a `.gitignore`. One source (`project-templates/common/.gitignore` in dotfiles) holds the shared rules; `actrepo apply` writes them as a block between `# >>> actrepo managed` and `# <<< actrepo managed`, replaces only that block, keeps the local lines, and `actrepo check` reports a block that differs from the source.

- First rules in the source: cargo-mutants output, and `/graphify-out/` (nothing of it is versioned; owner, 2026-11-30).
- Tests first: no file (created with the block), file without the block (block appended, local lines kept), stale block (replaced, local lines kept), two blocks or an unclosed marker (error, file untouched), `check` drift, `--dry-run` writes nothing. `cargo mutants` with 0 missed.
- Migration: each repository with a tracked `graphify-out/` drops it from the index (`git rm --cached`) in its own pull request.

### Order

1. Read-only verbs first (`pr view`, `pr list`, `branch remote`, `pr check`): additive, no risk.
2. Then the writing single verbs (`worktree add|remove`, `pr retarget|close`).
3. Then the `actautoma` workflows, each with its own ADR (what it may do alone, what stops it).
4. Then a rule in `~/.claude/AGENTS.md` (dotfiles) that makes raw `git`/`gh` the exception. The rule text is proposed in the dotfiles pull request of the same day.
5. Then the bulk case above (`actrepo sync`, then `actautoma sync-all`): it needs `pull`, `push --branch` and `branch remote` first.

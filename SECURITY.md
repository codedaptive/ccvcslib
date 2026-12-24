# Security Policy

The Code Chi VCS library runs git on behalf of the tool that calls it, inside repositories that tool points it at. A
tool trusts it to run the real git, to pass names and paths to git as data, and to answer about the repository it was
asked about. If you find a way to break that trust, please report it privately.

## What the design guarantees

- **It runs git and nothing else.** No `Vcs` question runs a git command of the caller's choosing. The layer crates
  under it (`ccvcslib-run-api`'s `GitRun` and `ccvcslib-git-run`, which answers it) take git's arguments by design:
  they are how the questions run git, and a tool that calls them directly chooses the command.
- **It runs the git on absolute `PATH` entries only.** Empty and relative entries are skipped, so a program named
  `git` in the working folder, or inside the repository being read, is never run.
- **Names are never read as options.** A revision name beginning with `-` gets no answer and git is not run, and a
  path beginning with `-` is passed so that git reads it as a path.
- **An inherited environment does not redirect it.** The variables that point git at another repository or object
  store, and config injected for one invocation (`GIT_CONFIG`, `GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_COUNT` and its
  numbered pairs), are removed before each call, so git answers about the folder it was asked about. The user's own
  config-file selectors (`GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM`, `GIT_CONFIG_NOSYSTEM`) are kept.
- **Hooks run only when asked.** `stage_all`, `commit_index` and `make_repository` turn every git hook off for the
  call. `commit_with_hooks` and `commit_with_hooks_signed_if_configured` run the repository's pre-commit and
  commit-msg hooks, and only those; the second also signs the commit as the repository's config asks.
- **It never waits on a prompt.** Git's terminal credentials prompt is turned off for every git call.

## What this does not defend against

- **A hostile git.** The library trusts the git program it finds on `PATH`. If an attacker controls an absolute
  `PATH` entry, they control what runs.
- **A hostile repository's own configuration.** Git reads the repository's config and the user's config as usual. The
  library removes injected variables; it does not sandbox git.
- **Hooks you ask it to run.** `commit_with_hooks` and `commit_with_hooks_signed_if_configured` run the repository's
  hooks, which are programs the repository owner wrote.

## Reporting a vulnerability

**Do not open a public issue.** Report it privately, either way:

- through GitHub's private vulnerability reporting:
  <https://github.com/codedaptive/ccvcslib/security/advisories/new>;
- by email to <security@codedaptive.com>.

Please include:

- the part affected (the question or type),
- the tag or commit,
- steps to reproduce.

Do not include secrets in a report or an issue.

## What to expect

- **Within 3 working days:** we acknowledge the report.
- **Within 10 working days:** we tell you whether we confirm it and how serious we judge it.
- **Within 90 days of the report:** we publish the fix in a new tag. The changelog entry for that tag says what was
  fixed, and a GitHub security advisory names the affected versions and credits you unless you ask us not to.

We work the problem privately until the fix is published. If a fix needs longer than 90 days, we agree a new date
with you before the 90 days run out. Please keep the report private until the fix is published or that date passes.

## Supported versions

Fixes go into the newest tag only.

# Charter: Code Chi VCS library

Loop 2, 2026-11-24. New; agreed with Bob in the chat of 2026-11-24.

---

**What it is.** The Code Chi VCS library (`ccvcslib`) is one Rust library through which every Code Chi tool asks questions of version control and makes its low-level changes to it. Git is the only system behind it today.

**Why.** Each tool had its own code for reading git, and one tool built on another's copy. A fix in one copy did not reach the others, and a halted team could block a running one. Bob: "agentic programming is moving fast and 6 month form now git might be replaced by a better system". The library is the one place where a new system would be added.

**What it does.**

1. It offers one set of questions, named for what the tools ask, not after git commands. Examples: the files tracked at a revision, the paths changed between two revisions, a file's content at a revision, the root of the working copy, and whether this folder holds only part of the repository.
2. A git backend answers every question. Git's command lines, output parsing, folder layout and platform differences stay inside it.
3. It carries the low-level writes Code Chi Wuji makes. They move in on Wuji's turn, through the same kind of neutral questions.
4. Each tool pins a tagged version of it in its build file. Whoever needs a fix makes it here and tags a new version. A tool that is behind moves its pin when it chooses.

**What it does not do.** Decide how a team uses version control: folders per task, join, land, publish and the guard are Code Chi Wuji's. Run programs other than the version-control system itself: each tool runs its own. The system's own hooks, run by the system during the operation asked for, are part of that operation; the library never finds, lists or runs a hook itself. Hold code for any system other than git until one is needed.

**What is always true.**

1. No Code Chi tool reads or writes version control except through this library.
2. Its public functions take and return plain values: paths, strings, revision ids, lists. So a Swift program can call it through a generated binding.
3. It works the same on macOS on Apple silicon, Linux and Windows.
4. A tagged version never changes. A tool's pinned version keeps building.

**What it needs.** Rust and git. Nothing from any Code Chi tool.

**How we know it works.** Every tool's git questions go through it, and a fix made once reaches each tool when that tool moves its pin.

---

## Draft notes (not part of the charter)

- **Name:** Bob, 2026-11-24: "code chi vcs library - ccvcslib".
- **Bob's decisions, 2026-11-24:**
  - One Rust git interface library, with no jj code ("just the pure git function under what we do today").
  - Its interface stays generic so another system can be added ("It still has a generatic interface that does allow another vcs to be added").
  - Running programs stays in each tool; Bob asked "Do those really belong together", and the answer was no.
  - The Chi app (Forge, later) may call it from Swift or write its own.
- **Starting point (my call):** Tessera's `crates/vcs`. It is already a set of neutral questions (`Vcs`, R-24 item 5) with a git backend, in small files. Questions Tao and Jin ask that it lacks come from Temperare's `procio/src/git`, mapped onto questions. Wuji's `gitio` writes come on Wuji's turn.
- **Who changes it:** for now creator holds the repository. A tool team that needs a change sends creator the change as a request. That is my call and the one I am least sure of; a team-held zone may suit better once several teams are running.

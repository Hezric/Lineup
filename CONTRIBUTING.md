# Contributing to Lineup

## Delivery and tracker

GitHub Issues in `Hezric/Lineup` is the formal tracker. A specification is a parent issue; implementation tickets are native sub-issues. Use `gh issue create` and `gh api repos/Hezric/Lineup/issues/<parent>/sub_issues -F sub_issue_id=<child-database-id>` to attach them. Dependencies are explicit issue links in the body. This declaration is complete: no separate tracker setup document is required, and formal delivery stays in Issues rather than `.scratch/`.

Labels map ticket state: `ready-for-agent` -> `in-progress` -> `done`; a blocked ticket uses `blocked` with the exact prerequisite. Accepting completion closes the ticket and records its commit/PR plus verification; close the parent when every sub-issue is accepted. Use Git and Issues for progress. Canonical domain language belongs in root `GLOSSARY.md` when needed, architectural rationale in `docs/adr/`, and delivered behavior in `docs/features/`. Create these lazily for real consumers. See [Public collaboration](AGENTS.md#public-collaboration).

## Delivery closeout

Finish the authorized delivery before ending: land the verified changes on main through the applicable CI, signing, and review gates; close completed delivery issues with evidence; safely remove owned temporary branches and test resources by exact identity; and synchronize both READMEs with the actual public result. Complete release, distribution, installation, and readback when already authorized; report missing authorization or prerequisites as remaining work. Confirm integration through the merged PR or main reachability before deleting delivery branches; preserve unmerged work, user-owned long-lived branches, and unrelated resources.

For a bounded task, resolve its delivery issues and PRs without sweeping unrelated backlog. When the user explicitly requests whole-repository closeout, inventory every open issue and PR in each named repository and give each a real disposition: complete and verify applicable work; close duplicate, obsolete, or incompatible proposals with the reason; retain genuinely unresolved items with their exact blocker and report them to the designated coordinator or user. Never merge failing CI, bypass signature/review gates, or close unresolved work merely to reach zero open items. State actual main, PR/issue, release/install, verification, cleanup, and remaining-work status in the handoff.

## Git and checks

- Work on `<type>/<short-desc>` branches, for example `feat/add-parser`; the type matches the change. One PR per coherent stage.
- Every commit and PR title uses lowercase `type(scope): subject` (or `type(scope)!:` for breaking changes). Lowercase where meaning permits; use backticks for technical tokens. Allowed types and exact validation live in `cchk.toml`. First commit: `chore(repo): initial commit`.
- Sign every commit and release tag with a GitHub-registered signing key. Configure an allowed-signers file locally to verify SSH signatures. Never turn off signing to work around an unavailable key.
- Run `cargo test -j 2 --locked`, `cargo build --release --locked`, `python3 tools/test_product_policy.py` and `python3 tools/product_policy.py` before proposing completion. CI requires `test` and `policy`, bound to GitHub Actions. Preserve both names when adding platform jobs.
- Main is signed and linear, forbids force pushes and deletion, and requires strict up-to-date checks. Agent work defaults to a PR, squash-merged through GitHub after green checks. Squash title is the PR title; body is the PR body. GitHub signs the resulting commit; read back verification. Merged branches are automatically deleted.
- Update a stale PR by rebasing locally onto `origin/main`, re-signing rewritten commits, and pushing with `--force-with-lease` to its development branch. Re-run checks. Use GitHub squash merging; update branches locally.
- A direct push must fast-forward main to the exact signed SHA already green on another branch and based on current main. Bot automation follows the same requirement or opens a PR. Keep the main ruleset free of bypass actors.
- Dependabot branches keep their native `dependabot/` names; their branch check alone is exempt. Scoped messages, tests, signatures, and squash merge still apply. Group updates weekly by ecosystem and allow automatic squash merge after CI.
- Run `python3 tools/product_policy.py` before delivery. Keep headers within 72 characters and aim for 50. Use lowercase prose, preserve brand casing and reserve backticks for technical tokens. Explain one change in a sentence or list multiple changes with `- ` bullets. Keep both README languages synchronized.

## Build from source

On Windows 11 x64, install Rust with rustup and the MSVC build tools, then run local Cargo commands through `pwsh -NoProfile -File scripts/with-build-cache.ps1 <tool> <arguments>`:

```powershell
pwsh -NoProfile -File scripts/with-build-cache.ps1 cargo build --release --locked
```

The executable is in `target/release/`. The [project build cache](docs/features/build-cache.md) is pruned automatically before reuse; verify it with `pwsh -NoProfile -File scripts/test-build-cache.ps1`.

## Release

Release only when the user explicitly asks. Mention the `Release due` issue when present. The reminder opens or updates one issue for a security fix (`fix(security):`), breaking change, five unreleased feat/fix/perf changes, or at least one such change after 30 days. It never releases automatically.

Ship an immediate change with its version bump and changelog in the same PR under a descriptive scoped Conventional Commit title. A release without an accompanying change uses a separate `chore(release): vX.Y.Z` PR containing only version bumps, changelog updates and lockfile version fields. Preserve merged history and never move an existing tag.

Use git-cliff with `cliff.toml` to determine the next SemVer and update `CHANGELOG.md`; bump `Cargo.toml` and `Cargo.lock` consistently. After its tested squash merge, verify the commit, create and verify a signed annotated `vX.Y.Z` tag on that commit, then push the tag. The release workflow tests, builds artifacts and SHA256, and publishes notes from that version's changelog section. Verify the Release and downloaded checksums. Protected `v*` tags are immutable; fix a bad release with a new version.

Report vulnerabilities privately using the repository Security tab. Contributions use the repository's MIT license.

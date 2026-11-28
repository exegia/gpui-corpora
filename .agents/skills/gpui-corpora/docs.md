# Documents and how far to trust them

The repo came from the `gpui-starter` template. Several documents still
describe that template. Status below is as of 2026-11-25. When a document and
the code disagree, the code wins; say so in your report.

## Current

| Document | Use it for |
| --- | --- |
| `AGENTS.md` (`CLAUDE.md` is an identical copy) | Hard rules: comments, prose, de-bloat, UI library order, quality gates, UI glitch check, review lenses. |
| `README.md` | Product behavior: window and pane model, route table, sign-in environment variables, dependency summary, dev watcher. |
| `docs/corpora-ui-integration.md` | The record of the Corpora UI install: what migrated, which Kit boundaries remain and why, every validation pass, the Ely removal plan, binary size measurements. Uncommitted on the snapshot date. |
| `docs/component-promotion.md` | The five-step path from an in-app prototype to a published Corpora UI component. |
| `docs/native-corpus.md` | Local corpus feature: limits (50 nodes per page, 100 search rows, 16,000 characters per passage), cancellation behavior, what was and was not validated. |
| `vendor/README.md` | Exactly which files differ from the published GPUI packages, where the glass pass came from, how to move to a newer GPUI, why Ely and Specular are vendored. |
| `crates/corpora_ui/assets/reicon/README.md` | Icon provenance, weight changes, mapping syntax, regeneration. |
| `crates/corpora_ui/src/atoms/tab/README.md` | The tab atom. |
| `.github/WORKFLOW.md`, `.github/BRANCH-AND-RELEASE-POLICY.md`, `.github/LIFECYCLE.md` | Branch flow, the six workflows, PR title types, SemVer rules, required checks (`check`, `guard`, `Detect hardcoded secrets`). |
| `.github/copilot-instructions.md` | Short pointer to the files above and the gate commands. |

## Sound guidance, not specific to this app

| Document | Notes |
| --- | --- |
| `docs/gpui-performance.md` | Render-loop failure modes and fixes, with a pre-ship checklist. Apply it to every new view or subscriber. |
| `docs/gpui-architecture.md` | State tiers, ownership, cancellation, task lifecycle, persistence, secrets, virtualization. Its examples come from an API-client app; the rules transfer. |
| `docs/accessibility-checklist.md` | The checklist and the rule that a node is announced only with an `.id(...)` and a role. Some listed known gaps name template features (query devtools, chat bodies) that this app does not have. |

## Stale: template leftovers

Do not follow these without checking each claim against the code.

| Document | What is wrong |
| --- | --- |
| `CONTRIBUTING.md` | Titled "GPUI Starter". Says nightly toolchain (the repo pins 1.99.1), clone URL of another repo, a `web/` directory that does not exist, PRs against `master` (the base is `dev`), and "How to add" steps with paths that do not exist. Its commit message and test-layout guidance still holds. |
| `docs/architecture.md` | Describes a single-crate layout under `src/`, GPUI Kit 0.7.3, `gpui-form` and `gpui-query` (neither is in the lockfile), a gallery, `AppRoute` and a `Page` enum. The concepts that survive are the config store, the event queue, the capability registry, lifecycle stages and the general init and shutdown order. `crates.md` in this skill has the current map. |
| `docs/releasing.md` | Describes a `release.yml` workflow that is not in `.github/workflows/`, a fork remote, `GPUI-Starter-*` asset names and `packaging/windows/README.md`, none of which exist here. The `scripts/build-*.sh` packaging scripts it refers to do exist. |
| `docs/qa-matrix.md` | An unfilled checklist. The deep-link example uses `gpui-starter://`; the scheme is `corpora://`. |
| `docs/plans/` (27 plans, `INDEX.md`, `_survey/`) | Showcase plans for the template: canvas, floating windows, audio, auth crate, desktop widgets. They cite files that are gone and Kit 0.7. Not a roadmap for Corpora (inference: nothing in the Corpora code or README refers to them). |
| `docs/research/` | Packaging and icon research written for the template, plus a liquid-glass launcher session log that patched a cargo checkout. Useful background when release packaging is picked up; not a description of current behavior. |
| `justfile` release and `gpui-query` recipes | `force-release`, `dispatch-release`, `watch-release` and `release-runs` target `hmziqagent/gpui-starter` through a `fork` remote that this checkout does not have. The `gpui-query-*` recipes toggle a dependency the app no longer uses. |
| `flake.nix` | Description still reads "gpui-starter flake". Not verified to build. |

## Contradictions to be aware of

- `README.md` says Copilot agent jobs need an organization policy.
  `.github/BRANCH-AND-RELEASE-POLICY.md` says there are no agentic workflows.
  The workflow directory holds only the six workflows listed in
  `.github/WORKFLOW.md`.
- `AGENTS.md` lists `cargo clippy --workspace --all-features`; `ci.yml` runs
  `cargo clippy --all-targets --all-features -- -D warnings` and
  `cargo test` without `--workspace`. See `lessons.md`.
- `.github/WORKFLOW.md` describes container registry and preview deployment
  commands. Those are configured through repository variables and secrets, not
  in the repo; whether they are set was not checked.

## Where new knowledge goes

- A rule for every contributor: `AGENTS.md`.
- A decision, validation record or migration note for one feature: a document
  in `docs/`, dated, stating what ran and what did not.
- A patch to a vendored crate: `vendor/README.md`.
- A cross-cutting lesson or a correction to this map: this skill.

Write all of it in the style `AGENTS.md` requires: direct, concrete, no filler.

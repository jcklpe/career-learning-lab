# Career Learning Lab
A custom learning management system for UT Career Success. The first milestone is a clickable Level 0 lesson with a reading, a knowledge check, and feedback.

## Run the lesson locally
Install Node.js 22.12 or newer, pnpm 12, and a current stable Rust toolchain. Run these commands from the repository root.

```sh
pnpm install --frozen-lockfile
pnpm build
cargo run --locked
```

Open <http://127.0.0.1:8080>. The Rust server serves the built Astro site and grades answers on the same origin. For frontend development, keep the Rust server running on port 8080 and run `pnpm dev` in a second terminal. Astro proxies `/api` to Rust. Restart Rust after editing the backend. The built site uses `dist/` by default. Set `CLL_DIST_DIR` or `CLL_BIND` to override the static directory or listening address.

## Prototype
Astro renders the Enterprise Resources reading as static HTML. A Vue island submits the fictional referral scenario to Rust (Axum) and displays feedback. The prototype uses sample data, and submissions are evaluated without storing attempts or identifying learners.

The reading lives in [Tailless content-graph/0.1](https://github.com/jcklpe/tailless-spec/blob/main/content-graph.md) format. The build runs the matching validator from `tailless-core` (`tailless-store`). The lesson renderer supports headings, paragraphs, and basic emphasis. Tail Editor authoring can be added later. The separate knowledge check is graded by the app.

## Verify changes
Run `pnpm check`, `pnpm build`, `cargo fmt --check`, and `cargo clippy --locked --all-targets -- -D warnings`. To validate the reading by itself, run `cargo run --locked -- --validate-content`.

## Start work
Restore the pinned workflow packages in an existing checkout.

```sh
git submodule update --init --recursive
git submodule status --recursive
```

Read [AGENTS.md](AGENTS.md) and [TODO.md](TODO.md). To onboard an agent, ask it to read [Setup Project Workflows](project-workflows/setup-project-workflows/SKILL.md) and follow “Onboard a collaborator.” To start a contribution, ask it to read [Coordinate Project Contribution](project-workflows/coordinate-project-contribution/SKILL.md). Design reviews use the [pinned Design Workflows procedures](design-workflows/README.md).

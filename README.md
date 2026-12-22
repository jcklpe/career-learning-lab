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

## Try PostgreSQL locally
Start Docker Desktop or a compatible Docker engine. If the repository has no `.env` file, create one with a generated local password.

```sh
(umask 077 && set -C && printf 'CLL_POSTGRES_PASSWORD=%s\n' "$(openssl rand -hex 24)" > .env)
```

If `.env` already exists, keep the existing `CLL_POSTGRES_PASSWORD` or add it once. Keep the same password for an initialized volume. The file is ignored by Git.

```sh
docker compose up -d --wait postgres
cargo run --locked -- --demo-db seed
cargo run --locked -- --demo-db list
cargo run --locked -- --demo-db record demo-riley ready 2026-12-03
cargo run --locked -- --demo-db list
```

The first command starts PostgreSQL on `127.0.0.1:55432`. The Rust commands apply migrations and work with three fictional learners. The second list shows Riley's pass date and 31 days to readiness. Each learner has one current review. Running the seed again fills in missing fixture rows and preserves edits. The Docker volume keeps records across restarts. Run `docker compose stop postgres` when you finish.

The Level 1 demo runs through the local Rust CLI. The web server continues to grade the Level 0 check without a database, and the readiness records have no web route. Use fake records for this workflow.

## Verify changes
Run `pnpm check`, `pnpm build`, `cargo fmt --check`, and `cargo clippy --locked --all-targets -- -D warnings`. To validate the reading by itself, run `cargo run --locked -- --validate-content`.

## Start work
Restore the pinned workflow packages in an existing checkout.

```sh
git submodule update --init --recursive
git submodule status --recursive
```

Read [AGENTS.md](AGENTS.md) and [TODO.md](TODO.md). To onboard an agent, ask it to read [Setup Project Workflows](project-workflows/setup-project-workflows/SKILL.md) and follow “Onboard a collaborator.” To start a contribution, ask it to read [Coordinate Project Contribution](project-workflows/coordinate-project-contribution/SKILL.md). Design reviews use the [pinned Design Workflows procedures](design-workflows/README.md).

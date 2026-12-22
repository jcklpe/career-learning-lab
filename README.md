# Career Learning Lab
A learning management system for UT Career Success. The first milestone is one Level 0 lesson a reviewer can click through from reading to a knowledge check and feedback.

## Prototype
Map the learner journey from the timeline and levels decks. Then build the Enterprise Resources lesson in Nuxt, Vue, TypeScript, and SCSS. Use a fictional referral scenario so the demo can run locally or as a static site with sample data.

Store lesson readings in the Tailless [content-graph/0.1 format](https://github.com/jcklpe/tailless-spec/blob/main/content-graph.md) and use `tailless-core` tooling to validate them. This keeps the source compatible with Tail Editor for future authoring. The first milestone covers the learner experience. The app owns the knowledge check and feedback. The hosting provider and the system of record for learner results are open decisions.

## Start work
Restore the pinned workflow packages in an existing checkout.

```sh
git submodule update --init --recursive
git submodule status --recursive
```

Read [AGENTS.md](AGENTS.md) and [TODO.md](TODO.md). To onboard an agent, ask it to read [Setup Project Workflows](project-workflows/setup-project-workflows/SKILL.md) and follow “Onboard a collaborator.” To start a contribution, ask it to read [Coordinate Project Contribution](project-workflows/coordinate-project-contribution/SKILL.md). Design reviews use the [pinned Design Workflows procedures](design-workflows/README.md).

---
attention: live
---
# Level 0 implementation and review
See [Level 0 lesson](level-0-lesson.md) for scope.

## Ready for review
- Click through the sample reading and check the referral prompt and feedback for fit.

## Implemented
- Render the Tailless reading and validate the graph with the reference Rust crate.
- Submit each answer to the Rust API and show its feedback inline.
- Serve the compiled frontend and API together for local review.

## Verified locally
- Astro type check and build, Tailless validation, Rust formatting and Clippy, and frozen dependency install passed.
- Chromium verified keyboard selection, all answer paths, retry after a failed request, and layout at 320 pixels. The reading was visible with JavaScript disabled.

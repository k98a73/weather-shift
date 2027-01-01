# CLAUDE.md

Behavioral guidelines to reduce common LLM coding mistakes. Merge with project-specific instructions as needed.

**Tradeoff:** These guidelines bias toward caution over speed. For trivial tasks, use judgment.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:
- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

For multi-step tasks, state a brief plan:
```
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

## Asking the user questions

When you ask the user a question that involves a choice:

- **Always present explicit options** — never an open-ended "what should I do?".
- **Always include exactly one recommended option**, marked clearly as the recommendation.
- Keep the option list short (two to four options). Put the recommended option first.
- If there is genuinely no choice to make, state what you are doing and why.

## Git workflow

- Never create a branch unless the user explicitly asks for one.
- When you propose or create a task branch name, derive it from the guide's `<prefix>/<issue-id>-<description>` convention. Do not copy Linear's `gitBranchName` literally — it often contains spaces, uppercase letters, or non-ASCII characters.

## Closing out a Linear ticket

A ticket is not done when the code works — it is done when Linear reflects it. Before telling the user that a ticket is implemented or moving it to a completed workflow state:

- **Check off** every verified acceptance criterion in the issue description (`[x]`). Never leave a box unchecked for work you verified.
- **Post** a Linear comment describing what changed, where (branch/commit or PR URL), and the verification evidence (tests, gates).
- **Ask** the user before moving the issue to a completed workflow state.

## Autonomous development

Agents implement and review. Humans set direction and do not review code, so the checks are the safety net. Follow [the development and review procedure](docs/agents/autonomous-development.md) for every change.

**Get the human's approval before:**

- Changing acceptance criteria, the API specification, or an ADR decision.
- Changing the DB design or migrations, deleting data, accessing the deployed DB, or deploying a revision that runs migrations.
- Changing project direction, cost (including AI, CI and AWS), permissions, credentials, approval rules, or public exposure. Never approve on behalf of the human.
- Weakening verification: editing CI workflows, lint settings (`Cargo.toml` `[lints]`, `clippy.toml`), `deny.toml`, `rust-toolchain.toml`, the coverage threshold or exclusions, secret-scanning exclusions, hooks, verification scripts, or branch protection; adding `#[allow]`, `#[expect]` or `#[ignore]`; deleting or loosening a test. Adding stricter checks needs no approval.

Everything else is the agent's call. Report what was approved in the PR body.

**Independent review:** before a PR is merged, a separate agent that does not share the implementation conversation reviews it. Give it only the ticket's acceptance criteria and the diff, and fix or answer every finding.

## Recording work in docs/articles

When work hits a snag, fails, or requires non-obvious troubleshooting, record it in `docs/articles/` as raw material for future technical articles. Follow the template at [docs/articles/_template.md](docs/articles/_template.md): one file per service/tool named after it (no dates), topics appended as `##` sections. Never include secrets, account emails, project IDs, or tokens.

## Agent skills

### Issue tracker

Issues are tracked in Linear (project: weather-shift). See `docs/agents/issue-tracker.md`.

### Domain docs

Single-context: one `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

When writing ADRs, follow these rules:

- Do not describe anything that can be learned from the code. An ADR records only the background, reasoning, and commitments that cannot be read from the code.
- Follow [docs/adr/TEMPLATE.md](docs/adr/TEMPLATE.md) for the format (file name, frontmatter, heading structure, status, and decision date).

### pstack

pstack is vendored in `.agents/` (skills, subagents, docs). Read the adapter for your tool once per session before following a pstack skill:

- **Claude Code**: `.agents/docs/harness/claude-code.md`. Because pstack is vendored here and not installed as a plugin, drop the `pstack:` prefix: use `/poteto-mode`, `poteto-agent`, `comment-sicko`.
- **Antigravity**: `.agents/docs/harness/antigravity.md`.

The other sections of this file take precedence over pstack skills (for example, Git workflow and asking the user questions).

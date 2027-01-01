# pstack in Google Antigravity

pstack skills use Cursor names. In Antigravity, read this file once per session instead of the Claude Code adapter that the skills mention, then map each Cursor name with the tables below. `<pstack>` means `.agents/`. If a Cursor field has no row, drop it and say so. Never pass a field or value the tool schema rejects.

## Tools

| Cursor | Antigravity |
| --- | --- |
| `Task` | `invoke_subagent`, with `Subagents` entries of `Prompt`, `Role`, `TypeName`, and optionally `Workspace` |
| `AskQuestion` | `ask_question` |
| Open a todolist, or copy steps into the todolist tool | Keep the list in a task artifact if the session offers one. Otherwise keep it in your reply and update it at each phase. |
| Run another pstack skill (`/name` or "the **name** skill") | Read `<pstack>/skills/<name>/SKILL.md` and follow it. The user types `/<name>`. |

## Subagent fields

| Cursor | Antigravity |
| --- | --- |
| `subagent_type: generalPurpose` | `TypeName: "self"` |
| `poteto-agent`, `comment-sicko` | `TypeName: "poteto-agent"`, `TypeName: "comment-sicko"` (defined in `.agents/agents/`) |
| `readonly: true` | `TypeName: "research"`, or say "do not edit files" in the prompt and check `git status` afterward |
| `environment: "cloud"` | `Workspace: "branch"` (isolated git worktree). Name the branch or commit the worker checks out. |
| `environment: "local"` | Omit. |
| `cloud_base_branch: <b>` | Tell the worker to check out `<b>` first. |
| `run_in_background: true` | Omit. |
| `resume` | `send_message` to the existing subagent |
| `file_attachments` | List the paths in the prompt. |

## Models

`invoke_subagent` takes no model. Subagents run on the model tier in their agent file (`inherit` by default), so ignore every model slug and `setup-pstack`, and do not write `pstack-models` rules. A review panel or arena therefore runs on one model: say so in the report.

## Paths

| Cursor | Antigravity |
| --- | --- |
| `.cursor/skills/`, `~/.cursor/skills/` | `.agents/skills/`, `~/.gemini/config/skills/` |
| `.cursor/rules/*.mdc`, always-applied rules | `AGENTS.md`, or `.agents/rules/*.md` |
| `https://github.com/cursor/plugins/blob/main/pstack/<path>` | `<pstack>/<path>` when that file exists |

## Cursor-only features

Antigravity has no Cursor Automations, Bugbot, Cursor cloud agents, transcripts in Cursor's layout, or built-in PR tool. When a step needs one, put one line in your reply, `Skipped in Antigravity: <step>. <reason>.`, then go on. For pull requests, use the forge command that the step gives, such as `gh pr create`.

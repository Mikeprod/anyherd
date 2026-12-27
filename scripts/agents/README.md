# Agents

Generates the Claude Code copies of the agents. Each agent's source is in `agents/<name>/`, and the copies in `.claude/agents/` are generated, so edit the source and run the script.

- `sync_agents.py`: writes each `agents/<name>/agent.md` to `.claude/agents/<name>.md`. `--check` fails when a copy is missing, stale or stray. See [docs/AGENT-WORKFLOW.md](../../docs/AGENT-WORKFLOW.md).

# Agents

Each folder here is one agent: `agent.md` is its prompt, and `CONTEXT.md` is its contract (use, inputs, process, output, check). The catalog of agents and when to run them is [docs/AGENT-WORKFLOW.md](../docs/AGENT-WORKFLOW.md).

Claude Code loads agents only from `.claude/agents/`, so each `agent.md` is copied there by `python -I scripts/agents/sync_agents.py`. Edit the folder, then run the script. The copies are checked in `scripts/check.ps1` and `scripts/check.sh`.

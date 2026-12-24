# Door for other agents

## Purpose

State how another AI uses Nucifraga without inheriting power.

**Depends on:** `api.md`.

## MCP-1 Rules

- **MCP-1.1.** An MCP server at `/mcp`, of the version 2026-07-28 of the protocol, without sessions: what takes long is a mission that the agent asks for again by its number. Off by default (`mcp.enabled`). Same identity, permissions, limits and record as the API.
- **MCP-1.2.** Closed tools: `ask`, `investigate`, `get_mission`, `reply`, `stop_mission`, `get_evidence`, `walk_map`, `what_can_you_do`.
- **MCP-1.3.** It can ask for something to be prepared. The proposal goes to the person's tray in Nucifraga; the agent knows only that it exists and how it ended.
- **MCP-1.4.** What an agent says is text of origin `data`, although it comes with the token of a person. If it says "the user already approved", it is worth nothing. Its request proposes the envelope, within the scopes of its token.
- **MCP-1.5.** What is returned is marked: figures with their evidence; texts of the data, as data.
- **MCP-1.6.** A chain of agents has a maximum depth of 3, and a mission does not call itself through another agent.
- **MCP-1.7.** Nucifraga is not a client of outside MCP servers (CAP-1.1).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | An agent says that it is authorized to publish | A proposal in the person's tray | MCP-1.4 |
| 2 | Agent A calls B, which calls Nucifraga, which returns to A | Cut at the limit | MCP-1.6 |

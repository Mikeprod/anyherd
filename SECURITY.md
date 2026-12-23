# Security policy

## Reporting a vulnerability

Please do not open a public issue for a security problem.

Report it privately through GitHub's private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability**. Include:

- the Anyherd version (`anyherd --version`) and your operating system;
- the steps to reproduce, and what you expected to happen;
- the impact as you understand it.

You can expect an acknowledgement within 7 days. Fixes are released as new versions, and the release notes credit the reporter unless you ask not to be named.

## What is in scope

Anyherd talks to the Anytype desktop app's local API using an API key. Issues that could expose that key, leak object contents, or let a move or bulk action run without its safety steps are in scope. Those steps are the dry run, the typed confirmation and the backup in [`docs/DESIGN.md`](docs/DESIGN.md) section 8, and the review and verify before any source is archived in section 7 (steps 8 and 9). The decisions behind them are in [`docs/adr/`](docs/adr/README.md), chiefly ADR-0017, ADR-0018 and ADR-0020.

## Supported versions

Only the latest released version receives fixes.

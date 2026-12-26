# api-notes-verifier

Compares every Anytype endpoint and JSON field used by the backend with the routes and live evidence on record. Its prompt is in [agent.md](agent.md).

## Use when

Backend code or its DTOs changed (`crates/backend`).

## Inputs

- `crates/backend/src`.
- `docs/API-REFERENCE.md` (the routes).
- `docs/API-NOTES.md` (the live evidence).

## Process

Lists each endpoint and field the backend uses, and matches it to a route and a live note. Runs `git` read commands only.

## Output

A final message listing each endpoint or field with no record.

## Check

Read-only. It never edits a file and never calls Anytype.

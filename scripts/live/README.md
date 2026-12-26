# Live

Helpers for the live integration tests, which need a running Anytype instance and the scratch spaces named by `ANYHERD_TEST_SPACE`. See [docs/LIVE-TESTS.md](../../docs/LIVE-TESTS.md) for the setup. The environment is loaded by the entry points in `scripts/` (`live-env.ps1` / `live-env.sh`).

- `probe_anytype.py`: calls the Anytype API and finds the scratch spaces by name. The live scripts run it before anything else.
- `scratch_listing.py`: lists the objects in the scratch spaces, optionally from a report file.

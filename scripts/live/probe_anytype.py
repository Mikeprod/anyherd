"""Checks that a running Anytype can serve the live tests (docs/LIVE-TESTS.md).

Run it from the repository root:

    python -I scripts/live/probe_anytype.py

It reads the environment, and it only reads from Anytype. It checks, in order:
the key is present, the API answers, the key is accepted, and the two scratch
spaces exist, each by its name. The spaces are found by name, so no space id is
written in the repository.

Environment:
    ANYHERD_URL            API base URL (default http://127.0.0.1:31009)
    ANYHERD_API_KEY        the key; without it the key file is read
    ANYHERD_KEY_FILE       key file (default ~/.config/anyherd/key)
    ANYHERD_TEST_SPACE_NAME    name of the source scratch space (default anyherd-test-source)
    ANYHERD_TARGET_SPACE_NAME  name of the target scratch space (default anyherd-test-target)

On success it prints one line per value to stdout, for example:
    ANYHERD_URL=http://127.0.0.1:31009
    ANYHERD_TEST_SPACE=<id of the source space>
    ANYHERD_TARGET_SPACE=<id of the target space>
On failure it prints one message to stderr and exits with 1. The key is never printed.
"""

import http.client
import json
import os
import sys
import time
import urllib.error
import urllib.request

DEFAULT_URL = "http://127.0.0.1:31009"
DEFAULT_KEY_FILE = os.path.join("~", ".config", "anyherd", "key")
DEFAULT_SOURCE_NAME = "anyherd-test-source"
DEFAULT_TARGET_NAME = "anyherd-test-target"
API_VERSION = "2025-11-08"
PAGE_SIZE = 100
TIMEOUT_SECONDS = 5
ATTEMPTS = 3
RETRY_DELAY_SECONDS = 1


class ProbeError(Exception):
    """A failed check. The message says what to do about it."""


def load_key(env):
    """The key from the environment, else from the key file. Never printed."""
    key = (env.get("ANYHERD_API_KEY") or "").strip()
    if key:
        return key
    path = os.path.expanduser(env.get("ANYHERD_KEY_FILE") or DEFAULT_KEY_FILE)
    try:
        with open(path, encoding="utf-8") as handle:
            key = handle.read().strip()
    except OSError:
        raise ProbeError(
            f"No key at {path}. Pair the app once with 'anyherd auth', "
            "or set ANYHERD_KEY_FILE to the key file."
        ) from None
    if not key:
        raise ProbeError(f"The key file {path} is empty. Pair the app again with 'anyherd auth'.")
    return key


def _get_space_page(base, key, offset):
    """One GET of a page of spaces. Raises urllib errors unchanged."""
    url = f"{base}/v2/spaces?limit={PAGE_SIZE}&offset={offset}"
    request = urllib.request.Request(
        url,
        headers={"Authorization": f"Bearer {key}", "Anytype-Version": API_VERSION},
    )
    with urllib.request.urlopen(request, timeout=TIMEOUT_SECONDS) as response:
        return response.read()


def _http_error(base, error):
    if error.code in (401, 403):
        return ProbeError(
            f"Anytype at {base} rejected the key (HTTP {error.code}). "
            "Pair the app again with 'anyherd auth', or check ANYHERD_KEY_FILE."
        )
    return ProbeError(
        f"Anytype at {base} answered HTTP {error.code} to the spaces request. "
        "Check that ANYHERD_URL points at the Anytype API."
    )


def _fetch_space_page(base, key, offset):
    """Retries connection failures and timeouts; an HTTP answer is final."""
    reason = "no answer"
    for attempt in range(ATTEMPTS):
        try:
            return _get_space_page(base, key, offset)
        except urllib.error.HTTPError as error:
            failure = _http_error(base, error)
            error.close()  # the error holds the response; close it, do not leave it to the GC
            raise failure from None
        except (ValueError, http.client.InvalidURL) as error:
            raise ProbeError(
                f"ANYHERD_URL is not usable ({error}). Set it to the address of the "
                "Anytype API, for example http://127.0.0.1:31009."
            ) from None
        except OSError as error:
            reason = str(getattr(error, "reason", error)) or type(error).__name__
            if attempt + 1 < ATTEMPTS:
                time.sleep(RETRY_DELAY_SECONDS)
    raise ProbeError(
        f"Anytype is not answering at {base} ({reason}). Start the desktop app. "
        "If it listens on another address, set ANYHERD_URL."
    )


def parse_space_page(raw, base):
    """The 'data' list of a spaces page, checked to hold objects with id and name."""
    try:
        body = json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        body = None
    data = body.get("data") if isinstance(body, dict) else None
    if not isinstance(data, list) or not all(
        isinstance(item, dict) and "id" in item and "name" in item for item in data
    ):
        raise ProbeError(f"{base} answered, but not as the Anytype API does. Check ANYHERD_URL.")
    return body, data


def list_spaces(base, key):
    """Every space the key can see, following the pages."""
    spaces, offset = [], 0
    while True:
        body, data = parse_space_page(_fetch_space_page(base, key, offset), base)
        spaces.extend(data)
        offset += len(data)
        if not body.get("has_more") or not data:
            return spaces


def resolve_name(spaces, name, env_var, role):
    """The id of the one space with this name."""
    matches = [space for space in spaces if space["name"] == name]
    if not matches:
        raise ProbeError(
            f"No space named '{name}' ({role}) in this Anytype. Create an empty space "
            f"with that name in the desktop app, or set {env_var} to the name of a "
            "space used only for tests."
        )
    if len(matches) > 1:
        raise ProbeError(
            f"{len(matches)} spaces are named '{name}' ({role}). Rename or remove the "
            "extra ones: each scratch name must match exactly one space."
        )
    return matches[0]["id"]


def probe(env):
    """Runs every check. Returns the (name, value) pairs to print on success."""
    base = (env.get("ANYHERD_URL") or DEFAULT_URL).strip().rstrip("/")
    key = load_key(env)
    spaces = list_spaces(base, key)
    source_name = env.get("ANYHERD_TEST_SPACE_NAME") or DEFAULT_SOURCE_NAME
    target_name = env.get("ANYHERD_TARGET_SPACE_NAME") or DEFAULT_TARGET_NAME
    source_id = resolve_name(spaces, source_name, "ANYHERD_TEST_SPACE_NAME", "source")
    target_id = resolve_name(spaces, target_name, "ANYHERD_TARGET_SPACE_NAME", "target")
    if source_id == target_id:
        raise ProbeError(
            f"'{source_name}' and '{target_name}' are the same space. "
            "The source and target must be two different spaces."
        )
    return [
        ("ANYHERD_URL", base),
        ("ANYHERD_TEST_SPACE", source_id),
        ("ANYHERD_TARGET_SPACE", target_id),
    ]


def main(env=None, out=None, err=None):
    env = os.environ if env is None else env
    out = sys.stdout if out is None else out
    err = sys.stderr if err is None else err
    try:
        pairs = probe(env)
    except ProbeError as error:
        print(f"Live test setup: {error}", file=err)
        return 1
    for name, value in pairs:
        print(f"{name}={value}", file=out)
    return 0


if __name__ == "__main__":
    sys.exit(main())

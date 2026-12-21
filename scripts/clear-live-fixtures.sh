#!/usr/bin/env bash
# Lists the anyterm-fixture-* objects in the source scratch space, active and
# in the Bin. With --yes it deletes them permanently. Without it, it only lists.
# Run after loading the environment:
#   . ./scripts/live-env.sh
#   ./scripts/clear-live-fixtures.sh          # list only
#   ./scripts/clear-live-fixtures.sh --yes    # delete permanently
# The fixtures come back with scripts/live-fixtures.sh.
# It writes only to ANYTERM_TEST_SPACE, and only to objects whose name starts with anyterm-fixture-.
# Needs curl and python3 ($PYTHON overrides it).

_anyterm_api() { # METHOD PATH [JSON]: prints the response body, fails on an HTTP error
    local args=(-fsS -X "$1" -H "Authorization: Bearer $ANYTERM_API_KEY" -H 'Anytype-Version: 2025-11-08')
    if [ "$#" -ge 3 ]; then
        args+=(-H 'Content-Type: application/json' --data "$3")
    fi
    curl "${args[@]}" "$ANYTERM_URL$2"
}

_anyterm_fixture_rows() { # prints "state id name" for each fixture object, active first
    local active archived
    active="$(_anyterm_api GET "/v2/spaces/$ANYTERM_TEST_SPACE/objects?limit=100")" || return 1
    archived="$(_anyterm_api POST "/v2/spaces/$ANYTERM_TEST_SPACE/search?limit=100" '{"filter":"is_archived=true"}')" || return 1
    "$_clear_python" -I -c '
import json, sys
prefix = "anyterm-fixture-"
for state, body in (("active", sys.argv[1]), ("archived", sys.argv[2])):
    for obj in json.loads(body)["data"]:
        if (obj.get("name") or "").startswith(prefix):
            print(state, obj["id"], obj["name"])
' "$active" "$archived"
}

_anyterm_clear_fixtures() {
    local yes=0
    if [ "${1:-}" = "--yes" ]; then yes=1; fi

    _clear_python="${PYTHON:-python3}"
    if [ -z "${ANYTERM_TEST_SPACE:-}" ] || [ -z "${ANYTERM_API_KEY:-}" ] || [ -z "${ANYTERM_URL:-}" ]; then
        echo "Load the environment first: . ./scripts/live-env.sh" >&2
        return 1
    fi
    # The source must be the space the probe finds by name, not any id set by hand.
    local verified
    verified="$("$_clear_python" -I scripts/probe_anytype.py)" || return 1
    if ! printf '%s\n' "$verified" | grep -Fqx "ANYTERM_TEST_SPACE=$ANYTERM_TEST_SPACE"; then
        echo "ANYTERM_TEST_SPACE is not the source scratch space. Load the environment: . ./scripts/live-env.sh" >&2
        return 1
    fi

    local rows state id name count
    rows="$(_anyterm_fixture_rows)" || return 1
    count=0
    if [ -n "$rows" ]; then
        count="$(printf '%s\n' "$rows" | wc -l | tr -d ' ')"
    fi
    echo "space $ANYTERM_TEST_SPACE: $count anyterm-fixture-* object(s)"
    if [ "$count" -eq 0 ]; then
        return 0
    fi
    while read -r state id name; do
        echo "  $state  $name  $id"
    done <<< "$rows"

    if [ "$yes" -eq 0 ]; then
        echo "Dry run: nothing deleted. Run with --yes to delete these permanently."
        return 0
    fi

    while read -r state id name; do
        if [ "$state" = "active" ]; then
            # The API archives an active object first; the permanent delete needs the archived one.
            _anyterm_api DELETE "/v2/spaces/$ANYTERM_TEST_SPACE/objects/$id" >/dev/null || return 1
        fi
        _anyterm_api DELETE "/v2/spaces/$ANYTERM_TEST_SPACE/objects/$id?permanent=true" >/dev/null || return 1
        echo "deleted permanently: $name $id"
    done <<< "$rows"

    rows="$(_anyterm_fixture_rows)" || return 1
    count=0
    if [ -n "$rows" ]; then
        count="$(printf '%s\n' "$rows" | wc -l | tr -d ' ')"
    fi
    echo "space $ANYTERM_TEST_SPACE: $count anyterm-fixture-* object(s) left"
}

_anyterm_clear_fixtures "$@"

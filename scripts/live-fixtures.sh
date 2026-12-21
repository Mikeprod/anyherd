#!/usr/bin/env bash
# Makes the objects that three live tests need in the source scratch space
# (docs/LIVE-TESTS.md, "Fixtures"). Run after loading the environment:
#   . ./scripts/live-env.sh
#   . ./scripts/live-fixtures.sh
# Source it, as shown, to keep the three variables in your shell. Run it with
# ./scripts/live-fixtures.sh to print them to paste instead.
# Idempotent: an object that already exists by name is reused, not made again.
# It writes only to ANYTERM_TEST_SPACE. A failure prints a message and returns
# without closing a sourcing shell. Needs curl and python3 ($PYTHON overrides it).

_anyterm_api() { # METHOD PATH [JSON]: prints the response body, fails on an HTTP error
    local args=(-fsS -X "$1" -H "Authorization: Bearer $ANYTERM_API_KEY" -H 'Anytype-Version: 2025-11-08')
    if [ "$#" -ge 3 ]; then
        args+=(-H 'Content-Type: application/json' --data "$3")
    fi
    curl "${args[@]}" "$ANYTERM_URL$2"
}

_anyterm_id_by_name() { # NAME: reads a JSON list on stdin, prints the id of the first object with that name
    "$_anyterm_python" -I -c '
import json, sys
for obj in json.load(sys.stdin)["data"]:
    if obj.get("name") == sys.argv[1]:
        print(obj["id"])
        break
' "$1"
}

_anyterm_new_task() { # NAME: creates a task object in the source space and prints its id
    local body
    body="$("$_anyterm_python" -I -c '
import json, sys
print(json.dumps({"type": "task", "name": sys.argv[1], "template": "none"}))
' "$1")" || return 1
    _anyterm_api POST "/v2/spaces/$ANYTERM_TEST_SPACE/objects" "$body" \
        | "$_anyterm_python" -I -c 'import json, sys; print(json.load(sys.stdin)["id"])'
}

_anyterm_archived_id_by_name() { # NAME: prints the id of an archived object with that name
    _anyterm_api POST "/v2/spaces/$ANYTERM_TEST_SPACE/search?limit=100" '{"filter":"is_archived=true"}' \
        | _anyterm_id_by_name "$1"
}

_anyterm_active_id_by_name() { # NAME: prints the id of an active object with that name
    _anyterm_api GET "/v2/spaces/$ANYTERM_TEST_SPACE/objects?limit=100" | _anyterm_id_by_name "$1"
}

_anyterm_live_fixtures() {
    _anyterm_python="${PYTHON:-python3}"
    if [ -z "${ANYTERM_TEST_SPACE:-}" ] || [ -z "${ANYTERM_API_KEY:-}" ] || [ -z "${ANYTERM_URL:-}" ]; then
        echo "Load the environment first: . ./scripts/live-env.sh" >&2
        return 1
    fi
    # The source must be the space the probe finds by name, not any id set by hand.
    local verified
    verified="$("$_anyterm_python" -I scripts/probe_anytype.py)" || return 1
    if ! printf '%s\n' "$verified" | grep -Fqx "ANYTERM_TEST_SPACE=$ANYTERM_TEST_SPACE"; then
        echo "ANYTERM_TEST_SPACE is not the source scratch space. Load the environment: . ./scripts/live-env.sh" >&2
        return 1
    fi

    # 1. Backup root: any ordinary object of the source space.
    local backup_name='anyterm-fixture-backup-root'
    local backup_id
    backup_id="$(_anyterm_active_id_by_name "$backup_name")" || return 1
    if [ -z "$backup_id" ]; then
        backup_id="$(_anyterm_new_task "$backup_name")" || return 1
    fi

    # 2. Bin target: an object archived into the source Bin.
    local bin_name='anyterm-fixture-bin-target'
    local bin_target_id
    bin_target_id="$(_anyterm_archived_id_by_name "$bin_name")" || return 1
    if [ -z "$bin_target_id" ]; then
        bin_target_id="$(_anyterm_new_task "$bin_name")" || return 1
        _anyterm_api DELETE "/v2/spaces/$ANYTERM_TEST_SPACE/objects/$bin_target_id" >/dev/null || return 1
    fi

    # 3. Bin root: an ordinary object whose body mentions the archived object.
    local root_name='anyterm-fixture-bin-root'
    local bin_root_id
    bin_root_id="$(_anyterm_active_id_by_name "$root_name")" || return 1
    if [ -z "$bin_root_id" ]; then
        bin_root_id="$(_anyterm_new_task "$root_name")" || return 1
        local body
        body="$("$_anyterm_python" -I -c '
import json, sys
object_id, name = sys.argv[1], sys.argv[2]
text = "<mention object_id=\"%s\">%s</mention>" % (object_id, name)
print(json.dumps({"ops": [{"op": "insert_blocks", "blocks": [{"type": "paragraph", "text": text}]}]}))
' "$bin_target_id" "$bin_name")" || return 1
        _anyterm_api PATCH "/v2/spaces/$ANYTERM_TEST_SPACE/objects/$bin_root_id" "$body" >/dev/null || return 1
    fi

    echo 'Set these before running the live tests (or let this script print them to paste):'
    echo "export ANYTERM_BACKUP_ROOT='$backup_id'"
    echo "export ANYTERM_BIN_ROOT='$bin_root_id'"
    echo "export ANYTERM_BIN_TARGET='$bin_target_id'"
    export ANYTERM_BACKUP_ROOT="$backup_id"
    export ANYTERM_BIN_ROOT="$bin_root_id"
    export ANYTERM_BIN_TARGET="$bin_target_id"
}

_anyterm_live_fixtures
_anyterm_status=$?
unset -f _anyterm_live_fixtures _anyterm_api _anyterm_id_by_name _anyterm_new_task \
    _anyterm_archived_id_by_name _anyterm_active_id_by_name
unset _anyterm_python

if (return 0 2>/dev/null); then
    return "$_anyterm_status"
fi
exit "$_anyterm_status"

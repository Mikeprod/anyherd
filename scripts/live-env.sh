#!/usr/bin/env bash
# Sets the environment for the live tests (docs/LIVE-TESTS.md). Run it from the
# repository root and source it:
#   . ./scripts/live-env.sh
# It reads the key from the key file and never prints it. The two scratch spaces
# are found by name by scripts/live/probe_anytype.py, which must pass before anything
# is exported.
#
# Sourced, not executed, so the variables stay in your shell. A failure prints a
# message and returns without closing the shell. Needs python3 ($PYTHON overrides it).

# Reads the optional .env.live (or $ANYHERD_ENV_FILE): NAME=value lines, ANYHERD_*
# names only. A variable already set in the shell wins, except the two space ids, which
# the probe sets. The key is refused here.
_anyherd_load_env_file() {
    local file="${ANYHERD_ENV_FILE:-.env.live}" line name
    [ -f "$file" ] || return 0
    while IFS= read -r line || [ -n "$line" ]; do
        line="${line%$'\r'}"
        case "$line" in '' | '#'*) continue ;; esac
        case "$line" in *'='*) ;; *) continue ;; esac
        name="${line%%=*}"
        name="${name//[[:space:]]/}"
        case "$name" in
            ANYHERD_API_KEY)
                echo "$file: the key is not read from a file here. Use the key file (ANYHERD_KEY_FILE)." >&2
                return 1
                ;;
            ANYHERD_*) ;;
            *) continue ;;
        esac
        if ! printenv "$name" > /dev/null 2>&1; then
            export "$name=${line#*=}"
        fi
    done < "$file"
}

_anyherd_live_env() {
    local python="${PYTHON:-python3}"

    _anyherd_load_env_file || return 1
    export ANYHERD_URL="${ANYHERD_URL:-http://127.0.0.1:31009}"

    local key_path="${ANYHERD_KEY_FILE:-$HOME/.config/anyherd/key}"
    if [ -z "${ANYHERD_API_KEY:-}" ] && [ -f "$key_path" ]; then
        ANYHERD_API_KEY="$(tr -d ' \t\r\n' < "$key_path")"
        export ANYHERD_API_KEY
    fi

    if [ ! -f scripts/live/probe_anytype.py ]; then
        echo "Run this from the repository root: . ./scripts/live-env.sh" >&2
        return 1
    fi

    local probe_output name value
    if ! probe_output="$("$python" -I scripts/live/probe_anytype.py)"; then
        return 1
    fi
    while IFS='=' read -r name value; do
        value="${value%$'\r'}"
        case "$name" in
            ANYHERD_URL) export ANYHERD_URL="$value" ;;
            ANYHERD_TEST_SPACE) export ANYHERD_TEST_SPACE="$value" ;;
            ANYHERD_TARGET_SPACE) export ANYHERD_TARGET_SPACE="$value" ;;
        esac
    done <<< "$probe_output"

    echo "live env: source=$ANYHERD_TEST_SPACE target=$ANYHERD_TARGET_SPACE url=$ANYHERD_URL. key loaded, not shown."
}

_anyherd_live_env
_anyherd_status=$?
unset -f _anyherd_live_env _anyherd_load_env_file

if (return 0 2> /dev/null); then
    return "$_anyherd_status"
fi
echo "Source this file so the variables stay in your shell: . ./scripts/live-env.sh" >&2
exit "$((_anyherd_status ? _anyherd_status : 1))"

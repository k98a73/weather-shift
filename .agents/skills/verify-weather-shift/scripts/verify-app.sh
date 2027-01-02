#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")" && git rev-parse --show-toplevel)"
base="$root/target/verification"
pg_bin="${PG_BIN:-/opt/homebrew/opt/postgresql@18/bin}"

usage() {
    cat >&2 <<'EOF'
usage: verify-app.sh launch
       verify-app.sh <command> <run-id> [args]
commands: doctor | url | req <name> <METHOD> <path> [json] | db-stop | db-start | app-stop | cleanup
req sends "Authorization: Bearer $WEATHER_SHIFT_TOKEN" when WEATHER_SHIFT_TOKEN is set
EOF
    exit 2
}

die() {
    echo "verify-app: $*" >&2
    exit 1
}

free_port() {
    python3 -I -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])'
}

app_pid_alive() {
    [ -f "$state/app.pid" ] || return 1
    local pid
    pid="$(cat "$state/app.pid")"
    [ "$(ps -o command= -p "$pid" 2>/dev/null)" = "$state/weather-shift" ]
}

db_running() {
    "$pg_bin/pg_ctl" -D "$state/pg" status >/dev/null 2>&1
}

db_start() {
    LC_ALL=C "$pg_bin/pg_ctl" -D "$state/pg" -w -t 30 -l "$evidence/postgres.log" \
        -o "-p $(cat "$state/db.port") -c listen_addresses=127.0.0.1 -c unix_socket_directories=''" \
        start >/dev/null
}

stop_app() {
    app_pid_alive || return 0
    local pid
    pid="$(cat "$state/app.pid")"
    kill -TERM "$pid"
    for _ in $(seq 50); do
        app_pid_alive || return 0
        sleep 0.1
    done
    die "app $pid did not exit within 5s of SIGTERM"
}

cleanup() {
    stop_app
    if [ -d "$state/pg" ]; then
        if db_running; then
            "$pg_bin/pg_ctl" -D "$state/pg" -w -m fast stop >/dev/null || die "could not stop PostgreSQL; kept $state"
        elif [ "$?" -ne 3 ]; then
            die "could not check PostgreSQL with $pg_bin/pg_ctl; kept $state"
        fi
    fi
    rm -rf "$state"
    echo "cleaned up; evidence kept in $evidence"
}

launch() {
    [ -x "$pg_bin/pg_ctl" ] || die "PostgreSQL 18 not found at $pg_bin (set PG_BIN)"
    pg_bin="$(cd "$pg_bin" && pwd -P)"
    run="$(date +%Y%m%d-%H%M%S)-$$"
    state="$base/$run/state"
    evidence="$base/$run/evidence"
    mkdir -p "$state" "$evidence"
    trap 'status=$?; [ $status -eq 0 ] || cleanup >&2; exit $status' EXIT

    printf '%s\n' "$pg_bin" >"$state/pg.bin"
    local executable
    executable="$(cd "$root" && cargo build --locked --quiet --bin weather-shift --message-format=json-render-diagnostics |
        python3 -I -c '
import json, sys
paths = [m["executable"] for m in map(json.loads, sys.stdin)
         if m.get("executable") and m["target"]["name"] == "weather-shift"]
if len(paths) != 1:
    sys.exit("expected one weather-shift executable from Cargo")
print(paths[0])
')"
    cp "$executable" "$state/weather-shift"
    {
        echo "head: $(git -C "$root" rev-parse HEAD)"
        echo "uncommitted:"
        git -C "$root" status --short
    } >"$evidence/build.txt"

    free_port >"$state/db.port"
    "$pg_bin/initdb" -D "$state/pg" -U postgres -A trust -E UTF8 --locale=C >/dev/null
    db_start

    local jwt_secret
    jwt_secret="$(python3 -I -c 'import secrets; print(secrets.token_hex(32))')"
    DATABASE_URL="postgres://postgres@127.0.0.1:$(cat "$state/db.port")/postgres" \
        BIND_ADDRESS=127.0.0.1:0 \
        JWT_SECRET="$jwt_secret" \
        nohup "$state/weather-shift" >"$evidence/app.log" 2>&1 </dev/null &
    echo $! >"$state/app.pid"

    local address=""
    for _ in $(seq 100); do
        address="$(sed -n 's/.*listening address=\(127\.0\.0\.1:[0-9]*\).*/\1/p' "$evidence/app.log")"
        [ -n "$address" ] && break
        app_pid_alive || die "app exited during startup: $(cat "$evidence/app.log")"
        sleep 0.1
    done
    [ -n "$address" ] || die "app did not report a listening address within 10s"
    echo "http://$address" >"$state/url"

    echo "run=$run"
    echo "url=http://$address"
    echo "evidence=$evidence"
}

doctor() {
    app_pid_alive || die "app process is not running"
    db_running || die "PostgreSQL is not running"
    local url port pid changed
    url="$(cat "$state/url")"
    port="${url##*:}"
    pid="$(cat "$state/app.pid")"
    lsof -nP -a -p "$pid" -iTCP:"$port" -sTCP:LISTEN >/dev/null || die "app $pid does not own port $port"
    changed="$(cd "$root" && find src migrations Cargo.toml Cargo.lock build.rs -type f -newer "$state/weather-shift")"
    [ -z "$changed" ] || die "sources changed after launch, relaunch: $changed"
    [ "$(curl -s -o /dev/null -w '%{http_code}' --max-time 10 "$url/health")" = 200 ] || die "/health is not 200"
    echo "ok: pid=$pid url=$url db_port=$(cat "$state/db.port")"
}

request() {
    [ $# -eq 3 ] || [ $# -eq 4 ] || usage
    local name="$1" method="$2" path="$3" out url
    out="$evidence/$name.http"
    url="$(cat "$state/url")$path"
    local flags=(-sS -i --max-time 10 -X "$method")
    [ "$method" = HEAD ] && flags=(-sS --max-time 10 --head)
    [ $# -eq 4 ] && flags+=(-H 'content-type: application/json' --data-raw "$4")
    [ -n "${WEATHER_SHIFT_TOKEN:-}" ] && flags+=(-H "authorization: Bearer $WEATHER_SHIFT_TOKEN")
    {
        echo "$method $url${4:+ $4}"
        [ -z "${WEATHER_SHIFT_TOKEN:-}" ] || echo "authorization: Bearer <redacted>"
        echo
        curl "${flags[@]}" "$url"
        echo
    } | tee "$out"
}

[ $# -ge 1 ] || usage
command="$1"
shift
if [ "$command" = launch ]; then
    launch
    exit 0
fi

[ $# -ge 1 ] || usage
run="$1"
shift
state="$base/$run/state"
evidence="$base/$run/evidence"
[ -d "$state" ] || die "unknown or already cleaned run: $run"
if [ -f "$state/pg.bin" ]; then
    pg_bin="$(cat "$state/pg.bin")"
fi

case "$command" in
    doctor) doctor ;;
    url) cat "$state/url" ;;
    req) request "$@" ;;
    db-stop) "$pg_bin/pg_ctl" -D "$state/pg" -w -m fast stop >/dev/null ;;
    db-start) db_start ;;
    app-stop) stop_app ;;
    cleanup) cleanup ;;
    *) usage ;;
esac

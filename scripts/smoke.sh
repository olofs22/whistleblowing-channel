#!/usr/bin/env bash
# Checks the running Docker Compose environment, including when parts of it are down.
# Stops the database and the API. Run `docker compose up -d` afterwards to start them again.
set -euo pipefail

base_url=${BASE_URL:-http://127.0.0.1:8080}
marker="smoke-test-$$"
body=$(mktemp)
trap 'rm -f "$body"' EXIT

expect() { # path, status, text in the body
  local status
  status=$(curl -s -m 15 -A "$marker" -o "$body" -w '%{http_code}' "$base_url$1")
  if [[ $status != "$2" ]] || ! grep -q "$3" "$body"; then
    echo "FAIL $1: expected $2 with '$3', got $status: $(cat "$body")" >&2
    exit 1
  fi
  echo "ok   $1 answers $2"
}

expect /api/health/live 200 '"status":"ok"'
expect /api/health/ready 200 '"status":"ok"'

# Sends a report, and follows it with the receipt code.
post() { # path, body, expected status
  local status
  status=$(curl -s -m 15 -A "$marker" -o "$body" -w '%{http_code}' -H 'Content-Type: application/json' \
    -d "$2" "$base_url$1")
  if [[ $status != "$3" ]]; then
    echo "FAIL $1: expected $3, got $status: $(cat "$body")" >&2
    exit 1
  fi
}
post /api/reports "{\"whatHappened\":\"$marker\",\"reporterIdentity\":\"$marker\"}" 201
code=$(sed -nE 's/.*"receiptCode":"([0-9A-Z]{20})".*/\1/p' "$body")
[[ -n $code ]]
post /api/follow-up/messages "{\"receiptCode\":\"$code\",\"text\":\"$marker\"}" 204
post /api/follow-up "{\"receiptCode\":\"$code\"}" 200
grep -q "\"text\":\"$marker\"" "$body"
post /api/follow-up '{"receiptCode":"00000000000000000000"}' 404
echo "ok   the receipt code opens the case"

# Nothing confidential is stored in plain text (ADR 0004).
dump=$(docker compose exec -T db pg_dump -U whistleblowing whistleblowing)
grep -q 'COPY public.messages' <<<"$dump"
# Binary columns are dumped as hexadecimal.
for secret in "$marker" "$code"; do
  if grep -qi -e "$secret" -e "$(printf '%s' "$secret" | od -An -tx1 | tr -d ' \n')" <<<"$dump"; then
    echo "FAIL the database contains a report, message or receipt code in plain text" >&2
    exit 1
  fi
done
echo "ok   reports and messages are stored without plain text"

docker compose stop -t 5 db
expect /api/health/ready 503 '"code":"service_unavailable"'
expect /api/health/live 200 '"status":"ok"'

docker compose stop -t 5 api
expect /api/health/live 504 ''
expect /en/ 200 '<app-root>'

# Logs must not identify a visitor (ADR 0005). The failed requests above are the likeliest to leak.
gateway=$(docker inspect "$(docker compose ps -q web)" --format '{{range .NetworkSettings.Networks}}{{.Gateway}}{{end}}')
[[ -n $gateway ]]
logs=$(docker compose logs --no-color web api)
if grep -F -e "$marker" -e "$gateway" -e "$code" <<<"$logs"; then
  echo "FAIL the logs contain a client address, user agent, report or receipt code" >&2
  exit 1
fi
echo "ok   the logs contain no client address, user agent, report or receipt code"

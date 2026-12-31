#!/bin/sh
# Local integration test. The dry-run service can never submit to CUPS.
set -eu
cd "$(dirname "$0")"
export ETY_KEY=OnlyForLocalDryRun ETY_LISTEN=127.0.0.1:17817 ETY_DRY_RUN=1
target/release/etykieciara-web &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
sleep 0.3
kill -0 "$pid"
python3 - <<'PY'
import os, json, urllib.request, urllib.error
def call(path, body=None, key=True, status=200):
    req = urllib.request.Request("http://" + os.environ["ETY_LISTEN"] + path)
    if key:
        req.add_header("X-Etykieciara", os.environ["ETY_KEY"])
    if body is not None:
        req.add_header("Content-Type","application/json")
        req.data=json.dumps(body).encode()
    try:
        response = urllib.request.urlopen(req,timeout=5)
    except urllib.error.HTTPError as error:
        response = error
    assert response.code == status, (path, response.code)
    return response.read()
assert b"Etykieciara" in call("/", key=False)
call("/api/status",key=False,status=403)
call("/api/print",{},key=False,status=403)
assert json.loads(call("/api/status"))==["proof",True,[]]
call("/api/cancel",[1],key=False,status=403)
call("/api/cancel",[1],status=403)
call("/api/cancel",[-1],status=422)
job={"copies":1,"pages":[[0]*7680,[0]*17664]}
assert b"[10, 23]" in call("/api/print",job)
call("/api/print",dict(job,copies=0),status=503)
call("/api/print",dict(job,pages=[[255]*7680]),status=503)
call("/api/print",dict(job,pages=[[0]*2]),status=503)
print("API OK")
PY

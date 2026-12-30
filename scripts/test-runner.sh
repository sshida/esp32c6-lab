#!/usr/bin/env bash
set -euo pipefail

BOARD_ID="${1:-1}"
DURATION="${2:-15}"
PROJECT="${3:-c6-test}"
PROJECT_DIR="/workspace/firmware/${PROJECT}"
TIMESTAMP="$(date +%Y%m%d_%H%M%S)"
LOG_FILE="/workspace/logs/${PROJECT}_board${BOARD_ID}_${TIMESTAMP}.log"

LINK_PATH="/dev/esp32c6_${BOARD_ID}"
FALLBACK_PORT="/dev/ttyACM$((BOARD_ID - 1))"

if [ -L "$LINK_PATH" ]; then
  PORT="$(readlink -f "$LINK_PATH")"
elif [ -e "$FALLBACK_PORT" ]; then
  PORT="$FALLBACK_PORT"
else
  PORT="$LINK_PATH"
fi

export EMBUILD_DIR="/workspace/.embuild/${PROJECT}"
mkdir -p "$EMBUILD_DIR" /workspace/logs
cd "$PROJECT_DIR"

if [ -f /opt/esp/idf/export.sh ]; then
  set +u
  source /opt/esp/idf/export.sh > /dev/null 2>&1
  set -u
fi

echo "Using port: ${PORT} (project: ${PROJECT})"
cargo espflash flash --port "$PORT"

for _ in $(seq 1 25); do
  [ -e "$PORT" ] && break
  sleep 0.2
done

if [ ! -e "$PORT" ]; then
  echo "ERROR: $PORT disappeared after flash" >&2
  exit 1
fi

PORT="$PORT" DURATION="$DURATION" LOG_FILE="$LOG_FILE" python3 - <<'PY'
import os, sys, time, serial

port = os.environ["PORT"]
duration = float(os.environ["DURATION"])
log_file = os.environ["LOG_FILE"]

with serial.Serial(port, 115200, timeout=0.5) as ser:
    ser.dtr = False
    ser.rts = True
    time.sleep(0.1)
    ser.rts = False
    ser.dtr = True

    deadline = time.monotonic() + duration
    with open(log_file, "wb") as f:
        while time.monotonic() < deadline:
            data = ser.read(4096)
            if data:
                f.write(data)
                f.flush()
                sys.stdout.buffer.write(data)
                sys.stdout.buffer.flush()
PY

echo "LOG_SAVED: ${LOG_FILE}"

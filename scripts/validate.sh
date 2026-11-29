#!/usr/bin/env bash
set -euo pipefail

export WINEDROID_STRICT=1
if [ "$(uname -s)" = "Linux" ]; then
  export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
fi

cd "$(dirname "$0")/.."

WEATHER_APK="${WINEDROID_WEATHER_APK:-$HOME/apks/app.weatheroverview_1.apk}"
OPENCALC_APK="${WINEDROID_OPENCALC_APK:-$HOME/apks/com.darkempire78.opencalculator_53.apk}"
CANDLE_APK="${WINEDROID_CANDLE_APK:-$HOME/apks/com.elasticrock.candle_14.apk}"
MEDTIMER_APK="${WINEDROID_MEDTIMER_APK:-$HOME/apks/com.exner.tools.meditationtimer_11.apk}"
CURRENCY_APK="${WINEDROID_CURRENCY_APK:-$HOME/apks/org.billthefarmer.currency_158.apk}"
SMOKE_DEADLINE_SECONDS=120

WINEDROID_ENV_RESET=(
  -u WINEDROID_TRACE
  -u WINEDROID_DEX_TRACE
  -u WINEDROID_PREFIX
  -u WINEDROID_HEADLESS
  -u WINEDROID_AUTOMATION_SCRIPT
  -u WINEDROID_AUTOMATION_LOG
  -u WINEDROID_AUTOMATION_INTERACTIVE
  -u WINEDROID_WINDOW_AUTOCLOSE_MS
  -u WINEDROID_WINDOW_AUTOCLICK_TARGETS
  -u WINEDROID_WINDOW_AUTOCLICK_VIEW_ID
  -u WINEDROID_WINDOW_AUTOCLICK_VIEW_IDS
  -u WINEDROID_WINDOW_AUTOCLICK_DIALOG_BUTTON
  -u WINEDROID_WINDOW_NATIVE_CONTROLS
  -u WINEDROID_RENDER_DUMP_PNG
  -u WINEDROID_RENDER_SCROLL_Y
  -u WINEDROID_UI_DUMP
  -u WINEDROID_MISSING_PRIMITIVE_LOG
)

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/winedroid-validate.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

fail() {
  echo "validate: FAILED — $1" >&2
  exit 1
}

echo "validate: comment citation checker self-test"
PYTHONDONTWRITEBYTECODE=1 python3 scripts/test_comment_citations.py >/dev/null || fail "comment citation checker self-test failed"

echo "validate: comment citation policy"
PYTHONDONTWRITEBYTECODE=1 python3 scripts/check_comment_citations.py --repository || fail "comment citation policy check failed"

for apk in "$WEATHER_APK" "$OPENCALC_APK" "$CANDLE_APK" "$MEDTIMER_APK" "$CURRENCY_APK"; do
  [ -f "$apk" ] || fail "benchmark APK not found: $apk (override with WINEDROID_WEATHER_APK / WINEDROID_OPENCALC_APK / WINEDROID_CANDLE_APK / WINEDROID_MEDTIMER_APK / WINEDROID_CURRENCY_APK)"
done

echo "validate: cargo fmt --check"
cargo fmt --check || fail "cargo fmt --check reported unformatted code"

echo "validate: browser page display smoke"
node --check web/app.js || fail "web/app.js has invalid JavaScript syntax"
node --check web/library_winedroid.js || fail "web/library_winedroid.js has invalid JavaScript syntax"
node --check scripts/test_web_runtime.mjs || fail "scripts/test_web_runtime.mjs has invalid JavaScript syntax"
node --check scripts/test_web_page.mjs || fail "scripts/test_web_page.mjs has invalid JavaScript syntax"
node scripts/test_web_page.mjs || fail "browser page display smoke failed"

echo "validate: cargo test --offline"
cargo test --offline -- --quiet || fail "test suite did not pass"

echo "validate: UI-dump differ self-test"
python3 scripts/test_diff_ui_dump.py >/dev/null || fail "scripts/diff_ui_dump.py self-test failed"

echo "validate: release build"
cargo build --release --offline || fail "release build failed"

BIN="$(pwd)/target/release/winedroid"

run_with_deadline() {
  local deadline="$1"
  shift
  "$@" &
  local pid=$!
  local waited=0
  while kill -0 "$pid" 2>/dev/null; do
    if [ "$waited" -ge "$deadline" ]; then
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
      return 124
    fi
    sleep 1
    waited=$((waited + 1))
  done
  wait "$pid"
}

run_smoke_impl() {
  local strict_mode="$1"
  local name="$2"
  local smoke_apk="$3"
  local script_body="$4"
  local prefix="${5:-$WORK_DIR/prefix-$name}"
  local script="$WORK_DIR/$name.auto"
  printf '%s\n' "$script_body" >"$script"

  local status=0
  if [ "$strict_mode" = "best-effort" ]; then
    run_with_deadline "$SMOKE_DEADLINE_SECONDS" \
      env "${WINEDROID_ENV_RESET[@]}" \
      -u WINEDROID_STRICT \
      WINEDROID_HEADLESS=1 \
      WINEDROID_PREFIX="$prefix" \
      WINEDROID_AUTOMATION_SCRIPT="$script" \
      WINEDROID_WINDOW_AUTOCLOSE_MS=25000 \
      "$BIN" "$smoke_apk" >"$WORK_DIR/$name.log" 2>&1 || status=$?
  else
    run_with_deadline "$SMOKE_DEADLINE_SECONDS" \
      env "${WINEDROID_ENV_RESET[@]}" \
      WINEDROID_HEADLESS=1 \
      WINEDROID_PREFIX="$prefix" \
      WINEDROID_AUTOMATION_SCRIPT="$script" \
      WINEDROID_WINDOW_AUTOCLOSE_MS=25000 \
      "$BIN" "$smoke_apk" >"$WORK_DIR/$name.log" 2>&1 || status=$?
  fi

  if [ "$status" -ne 0 ]; then
    cat "$WORK_DIR/$name.log" >&2
    if [ "$status" -eq 124 ]; then
      fail "$name smoke hung past ${SMOKE_DEADLINE_SECONDS}s and was killed"
    fi
    fail "$name smoke exited nonzero"
  fi
}

run_smoke() {
  run_smoke_impl strict "$@"
}

run_smoke_best_effort() {
  run_smoke_impl best-effort "$@"
}

echo "validate: Weather Overview smoke (switch to Fahrenheit and persist across restart)"
WEATHER_PREFIX="$WORK_DIR/prefix-weather"
run_smoke_best_effort weather-set-fahrenheit "$WEATHER_APK" '0    waitidle 8000
300  tap id action_settings
500  waittext "Measure units" 5000
300  tap 210:253
500  waittext "Fahrenheit" 4000
300  tap text "Fahrenheit"
500  waitidle 2000' "$WEATHER_PREFIX"
run_smoke_best_effort weather-reopen-fahrenheit "$WEATHER_APK" '0    waitidle 8000
0    assert text "℉"
0    assert notext "℃"
300  tap id action_settings
500  waittext "Measure units" 5000
0    assert text "Fahrenheit"
0    assert notext "Celsius"' "$WEATHER_PREFIX"

echo "validate: Meditation Timer smoke (open entry, start timer, stop after 3s)"
run_smoke_best_effort med "$MEDTIMER_APK" '0    waittext "Basic 1 - Arriving" 10000
300  tap 150:155
500  waittext "Start" 5000
300  tap 350:725
500  waittext "Stop" 5000
0    assert text "00:"
3000 tap 350:725
500  waittext "Start" 5000
500  waitidle 3000
0    assert notext "Stop"'

echo "validate: Candle smoke (open color settings, drag sliders, verify color changes)"
CANDLE_BEFORE="$WORK_DIR/candle-before.png"
CANDLE_AFTER="$WORK_DIR/candle-after.png"
run_smoke_best_effort candle "$CANDLE_APK" "0    waitidle 8000
0    screenshot $CANDLE_BEFORE
300  tap 210:725
500  waittext \"Settings\" 5000
300  swipe 70:554 220:554 300 10
400  swipe 390:610 200:610 300 10
500  waitidle 3000
0    screenshot $CANDLE_AFTER"
python3 - "$CANDLE_BEFORE" "$CANDLE_AFTER" <<'PY' || fail "Candle color did not change after adjusting sliders"
import struct, sys, zlib

def read_rgb(path, x, y):
    data = open(path, "rb").read()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"not a PNG: {path}"
    pos = 8
    idat = bytearray()
    w = h = bpp = 0
    while pos < len(data):
        length, ctype = struct.unpack(">I4s", data[pos:pos + 8])
        chunk = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            w, h, bit_depth, color_type = struct.unpack(">IIBB", chunk[:10])
            assert bit_depth == 8 and color_type in (2, 6)
            bpp = 4 if color_type == 6 else 3
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break
    raw = zlib.decompress(bytes(idat))
    stride = w * bpp
    prev = bytearray(stride)
    for row in range(y + 1):
        base = row * (stride + 1)
        filt = raw[base]
        cur = bytearray(raw[base + 1:base + 1 + stride])
        if filt == 1:
            for i in range(bpp, stride):
                cur[i] = (cur[i] + cur[i - bpp]) & 0xFF
        elif filt == 2:
            for i in range(stride):
                cur[i] = (cur[i] + prev[i]) & 0xFF
        elif filt == 3:
            for i in range(stride):
                a = cur[i - bpp] if i >= bpp else 0
                cur[i] = (cur[i] + ((a + prev[i]) >> 1)) & 0xFF
        elif filt == 4:
            for i in range(stride):
                a = cur[i - bpp] if i >= bpp else 0
                b = prev[i]
                c = prev[i - bpp] if i >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                cur[i] = (cur[i] + pr) & 0xFF
        prev = cur
    return tuple(prev[x * bpp:x * bpp + 3])

before = read_rgb(sys.argv[1], 210, 150)
after = read_rgb(sys.argv[2], 210, 150)
if min(before) < 245:
    raise SystemExit(f"expected initial Candle background to be white, got {before}")
if max(after) - min(after) < 50:
    raise SystemExit(f"expected Candle background to change to a chromatic color, got before={before} after={after}")
PY

echo "validate: Open Calculator smoke (no title, menu, 7+8=15, 6x7=42, About and back)"
run_smoke calc-math "$OPENCALC_APK" '0    waittext "AC" 8000
0    assert notext "Calculator"
0    assert notext "com.darkempire78"
300  tap 390:30
300  waittext "Settings" 4000
0    assert text "About"
0    assert text "Clear History"
300  tap 58:507
300  assert notext "Settings"
300  tap 58:406
300  tap 361:608
300  tap 159:406
300  tap 361:709
0    waitidle 3000
0    assert text "15"
300  tap text "AC"
300  tap text "6"
300  tap text "×"
300  tap text "7"
300  tap text "="
0    waitidle 3000
0    assert text "42"
300  tap id menuButton
300  waittext "About" 4000
300  tap text "About"
500  waittext "GitHub" 5000
0    assert text "Version 3.2.0 (53)"
0    assert notext "AC"
300  tap id about_back_button
500  waittext "AC" 5000
0    assert notext "GitHub"'

echo "validate: Open Calculator smoke (settings view opens)"
run_smoke calc-settings "$OPENCALC_APK" '0    waittext "AC" 8000
300  tap 390:30
300  waittext "Settings" 4000
300  tap 302:176
500  waittext "GENERAL" 5000'

echo "validate: Currency smoke (menu -> Help -> back -> add BRL -> select BRL)"
CURRENCY_UI="$WORK_DIR/currency-final.xml"
run_smoke currency "$CURRENCY_APK" "0    waittext \"EUR\" 8000
300  tap id android:id/home
300  waittext \"Help\" 4000
300  tap text \"Help\"
500  waittext \"Simple currency conversion.\" 4000
300  tap id android:id/home
500  waittext \"EUR\" 4000
300  tap id action_add
500  waittext \"BRL\" 4000
300  tap 200:242
500  waittext \"Brasilian real\" 4000
300  tap 200:506
500  waitidle 3000
0    assert text \"BRL\"
0    assert text \"R\$\"
0    dump ui $CURRENCY_UI"
grep -q 'text="BRL" resource-id="org.billthefarmer.currency:id/name"' "$CURRENCY_UI" \
  || fail "Currency did not switch active base currency to BRL"

echo "validate: OK"

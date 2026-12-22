#!/usr/bin/env bash
# Runs the reminder under Xvfb (software Vulkan) and captures every ported
# scene and timer style.
set -u
mkdir -p screenshots
export DISPLAY=:99
Xvfb :99 -screen 0 1280x720x24 >/dev/null 2>&1 &
XVFB=$!
sleep 2

shot() {
  name=$1
  shift
  config='{"durationSecs":75,"screenTimeHours":2,"screenTimeMinutes":14,"tasks":[{"id":1,"title":"Review pull request","reminder_time":"15:30"},{"id":2,"title":"Stretch and refill water"}]}'
  reminder-gpui/target/debug/blink-eye-reminder --config "$config" --windowed 1280x720 "$@" >"screenshots/$name.log" 2>&1 &
  APP=$!
  sleep 6
  xdotool mousemove 380 250 mousemove 420 270 mousemove 470 300
  sleep 1
  import -window root "screenshots/$name.png"
  if ! kill -0 $APP 2>/dev/null; then echo "$name exited early" >>screenshots/failures.txt; fi
  kill $APP 2>/dev/null
  wait $APP 2>/dev/null
}

shot iridescence-circle --style iridescence --timer circle
shot galaxy-dial --style galaxy --timer dial
shot floatinglines-vertical --style floatinglines --timer vertical
shot default-bar-light --style default --timer bar --theme light
for style in aurora gradient beamoflife freesprit starry meteor particles canvas darkveil dither balatro crtwarp; do
  shot "$style" --style "$style"
done
shot aurora-light --style aurora --theme light

kill $XVFB
[ ! -s screenshots/failures.txt ]

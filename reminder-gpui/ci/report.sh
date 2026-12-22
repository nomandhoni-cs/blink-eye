#!/usr/bin/env bash
# Emits build errors and the screenshot contact sheet as check annotations.
escape() { sed -e 's/%/%25/g' | awk '{printf "%s%%0A", $0}'; }

if [ -f build.log ] && grep -qE "^(error|warning: unused)|test result: FAILED|panicked" build.log; then
  grep -E -A14 "^error|panicked|^failures:" build.log | head -c 36000 >errors.txt
  split -b 3800 errors.txt chunk_
  i=0
  for f in chunk_*; do
    echo "::error title=build $i::$(escape <"$f")"
    i=$((i + 1))
    [ $i -ge 9 ] && break
  done
fi

for f in screenshots/failures.txt screenshots/*.log; do
  [ -s "$f" ] && echo "::warning title=$(basename "$f")::$(head -c 1500 "$f" | escape)"
done

if [ -f screenshots/sheet.jpg ]; then
  base64 -w0 screenshots/sheet.jpg >sheet.b64
  split -b 60000 sheet.b64 part_
  i=0
  for f in part_*; do
    echo "::notice title=sheet $i::$(cat "$f")"
    i=$((i + 1))
    [ $i -ge 9 ] && break
  done
fi
exit 0

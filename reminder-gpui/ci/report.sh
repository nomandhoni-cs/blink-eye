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

prefix=${1:-frame}

# One check run per frame: its output text holds the JPEG as base64 (64 KB).
for image in screenshots/*.png screenshots/*.jpg; do
  [ -f "$image" ] || continue
  name=$(basename "${image%.*}")
  if [[ $image == *.jpg ]]; then
    base64 -w0 "$image" >frame.b64 # already sized by reference.mjs
  else
    for setting in 960x540:82 960x540:65 960x540:45 960x540:30 640x360:55 480x270:50; do
      convert "$image" -resize "${setting%:*}" -quality "${setting#*:}" frame.jpg
      base64 -w0 frame.jpg >frame.b64
      [ "$(wc -c <frame.b64)" -lt 65000 ] && break
    done
  fi
  jq -n --arg name "$prefix $name" --arg sha "$GITHUB_SHA" --rawfile text frame.b64 \
    '{name: $name, head_sha: $sha, conclusion: "neutral", output: {title: $name, summary: "screenshot", text: $text}}' |
    gh api "repos/$GITHUB_REPOSITORY/check-runs" --input - >/dev/null
done
exit 0

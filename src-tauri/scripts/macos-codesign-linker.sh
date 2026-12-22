#!/bin/sh
set -eu

REAL_LINKER="${SWALOKA_REAL_LINKER:-/usr/bin/cc}"
OUTPUT=""
PREV=""

for arg in "$@"; do
  if [ "$PREV" = "-o" ]; then
    OUTPUT="$arg"
    PREV=""
    continue
  fi
  case "$arg" in
    -o) PREV="-o" ;;
    -o*) OUTPUT="${arg#-o}" ;;
  esac
done

"$REAL_LINKER" "$@"

if [ -n "$OUTPUT" ] && [ -f "$OUTPUT" ]; then
  case "$(basename "$OUTPUT")" in
    swaloka-profiles|swaloka-profiles-*|swaloka_profiles-*)
      /usr/bin/codesign --force --sign "Swaloka Profiles Dev" "$OUTPUT" >/dev/null 2>&1 || true
      ;;
  esac
fi

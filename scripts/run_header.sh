#!/usr/bin/env bash
# Self-extracting launcher header. scripts/build_unix.sh fills @ID@ and @EXE_REL@ and appends a tar.gz payload whose
# root holds .nmr5-manifest: one "<size> <relative path>" line per file, sorted with LC_ALL=C.
set -Eeuo pipefail
id='@ID@'
exe_rel='@EXE_REL@'
cache_root="${XDG_CACHE_HOME:-$HOME/.cache}/nmr5_rtu"
app="$cache_root/$id"

# True when every manifest file exists with its size. One find for the whole tree, no process per file.
# comm -23 prints only manifest lines missing from the tree, so files the app created later do not count.
verified() {
  [[ -x "$app/$exe_rel" && -f "$app/.nmr5-manifest" ]] || return 1
  local missing
  missing="$(find "$app" -type f ! -name .nmr5-manifest -printf '%s %P\n' | LC_ALL=C sort |
    LC_ALL=C comm -23 "$app/.nmr5-manifest" -)" || return 1
  [[ -z "$missing" ]]
}

if ! verified; then
  mkdir -p "$cache_root"
  tmp="$(mktemp -d "$cache_root/.$id.XXXXXX")"
  trap 'rm -rf -- "$tmp"' EXIT
  line="$(awk '/^__PAYLOAD_BELOW__$/ {print NR + 1; exit}' "$0")"
  tail -n +"$line" "$0" | tar -xz -C "$tmp"
  rm -rf -- "$app"
  mv -- "$tmp" "$app"
  trap - EXIT
fi

# Remove the other extractions of this app (same name up to the version, e.g. "nmr5-rtu-bitbyte-cpp-")
# unless a process still runs from them. Unfinished ".<id>.XXXXXX" folders start with a dot: not matched.
prefix="${id%%-[0-9]*}-"
cache_real="$(cd "$cache_root" && pwd -P)"
running=""
for old in "$cache_real/$prefix"*; do
  [[ -d "$old" && "$old" != "$cache_real/$id" ]] || continue
  # Read once, and only when there is something to remove; other users' processes are not readable.
  [[ -n "$running" ]] || running=$'\n'"$(readlink /proc/[0-9]*/exe 2>/dev/null || true)"
  [[ "$running" == *$'\n'"$old/"* ]] || rm -rf -- "$old" || true
done

# shellcheck disable=SC2093 # nothing below is script: the marker line starts the binary payload
exec "$app/$exe_rel" "$@"
__PAYLOAD_BELOW__

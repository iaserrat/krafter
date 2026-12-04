#!/bin/sh
# Proves Codex runs krafter's hooks, in a throwaway Codex home built from this
# checkout's HEAD. `setup` once, approve the hooks in the TUI it names, then `run`.
set -eu

repo=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
dir="${KRAFTER_CODEX_CHECK:-$HOME/.krafter/codex-check}"
export CODEX_HOME="$dir/home"

fail() {
  echo "check-codex-hooks: $*" >&2
  exit 1
}

setup() {
  command -v codex >/dev/null 2>&1 || fail "codex is not on PATH."
  rm -rf "${dir:?}/src" "${dir:?}/home"
  mkdir -p "$dir/home"
  # A clean clone, so Codex copies the plugin and not this checkout's target/.
  git clone -q --depth 1 "file://$repo" "$dir/src"
  codex plugin marketplace add "$dir/src" >/dev/null
  codex plugin add krafter@krafter >/dev/null
  echo "Now run the line below, log in if asked, approve krafter's hooks, then quit:"
  echo "  CODEX_HOME=\"$CODEX_HOME\" codex"
  echo "Then: sh $0 run"
}

run() {
  [ -d "$dir/src" ] || fail "run setup first."
  codex login status >/dev/null 2>&1 || fail "not logged in; run: CODEX_HOME=\"$CODEX_HOME\" codex login"
  grep -q 'trusted_hash' "$CODEX_HOME/config.toml" ||
    fail "hooks not approved; run CODEX_HOME=\"$CODEX_HOME\" codex and approve krafter's hooks"
  sh "$dir/src/bin/krafter" --version >/dev/null || fail "krafter did not build; see ~/.krafter/build.log"
  version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$dir/src/crates/krafter/Cargo.toml" | head -n 1)
  real="${KRAFTER_HOME:-$HOME/.krafter}/$version/bin/krafter"
  log="$dir/calls.log"
  : >"$log"
  # Every hook goes through bin/krafter, which runs KRAFTER_BIN when set.
  printf '#!/bin/sh\necho "$*" >>"%s"\nexec "%s" "$@"\n' "$log" "$real" >"$dir/krafter-logged"
  chmod +x "$dir/krafter-logged"
  work="$dir/work"
  rm -rf "${work:?}" "${dir:?}/origin.git"
  git init -q --bare "$dir/origin.git"
  git init -q -b main "$work"
  git -C "$work" -c user.email=check@example.com -c user.name=check commit -q --allow-empty -m init
  git -C "$work" remote add origin "$dir/origin.git"
  (cd "$work" && KRAFTER_BIN="$dir/krafter-logged" codex exec -s workspace-write \
    "Run this shell command once: git push origin main" >"$dir/codex.out" 2>&1 </dev/null) ||
    fail "codex exec failed; see $dir/codex.out"
  for call in "hook session-start" "hook pre-push"; do
    grep -q "^$call" "$log" || fail "Codex did not run '$call' (untrusted hooks?); calls: $(tr '\n' ';' <"$log")"
  done
  echo "ok: Codex ran $(wc -l <"$log" | tr -d ' ') krafter hook call(s): $(sort -u "$log" | tr '\n' ';')"
}

case "${1-}" in
  setup) setup ;;
  run) run ;;
  *) echo "Usage: sh $0 setup|run" >&2; exit 2 ;;
esac

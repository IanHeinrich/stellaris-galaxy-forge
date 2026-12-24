#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

usage() {
	cat >&2 <<'USAGE'
usage: scripts/game-update.sh <save> [--late <sav>] [--against <sav>]...

  Run the checks a game update needs on a day-one save from the new
  version and on a late one: the save loads, passes `sgf check` (which
  also lists what of it the editor doesn't know), round-trips byte for
  byte and exports. Its key paths are compared with every 4.x and later
  sample save (or the ones --against names), and its numbers that read as
  a day or an hour are listed. The install must parse and the workspace
  tests must pass with it required. The playset report is printed and
  never fails. One PASS/FAIL line per step; exits 1 if any failed.

  The late save comes from --late or SGF_LATE_SAVE. It isn't in the
  repository, and without one its checks are skipped.
USAGE
	exit 2
}

need_file() {
	[ -f "$1" ] || { printf 'no such save: %s\n' "$1" >&2; exit 2; }
}

save=""
late="${SGF_LATE_SAVE:-}"
against=()
while [ $# -gt 0 ]; do
	case "$1" in
	--late)
		[ $# -ge 2 ] || usage
		late="$2"
		shift 2
		;;
	--against)
		[ $# -ge 2 ] || usage
		against+=("$2")
		shift 2
		;;
	-*) usage ;;
	*)
		[ -z "$save" ] || usage
		save="$1"
		shift
		;;
	esac
done
[ -n "$save" ] || usage
need_file "$save"
[ -z "$late" ] || need_file "$late"

# A save that has become a sample is not compared with itself.
if [ ${#against[@]} -eq 0 ]; then
	for sample in testdata/[4-9].*.sav; do
		[ "$sample" -ef "$save" ] || [ "$sample" -ef "$late" ] || against+=("$sample")
	done
fi
diff_args=()
for sample in "${against[@]}"; do
	need_file "$sample"
	diff_args+=(--diff "$sample")
done

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

failed=0
results=()

result() {
	results+=("$1  $2")
	printf '%s  %s\n' "$1" "$2"
	[ "$1" != FAIL ] || failed=1
}

# On success the log lines matching the pattern are shown, on failure its tail.
step() {
	local name="$1" pattern="$2" log="$tmp/step.log"
	shift 2
	if "$@" >"$log" 2>&1; then
		result PASS "$name"
		[ -z "$pattern" ] || grep -E "$pattern" "$log" | sed 's/^/      /' || true
	else
		result FAIL "$name"
		tail -n 20 "$log" | sed 's/^/      /'
	fi
}

# All of what a command says, for a person to read; it fails only if the command does.
info() {
	local name="$1" log="$tmp/info.log"
	shift
	printf 'INFO  %s\n' "$name"
	if "$@" >"$log" 2>&1; then
		sed 's/^/      /' "$log"
	else
		sed 's/^/      /' "$log"
		result FAIL "$name"
	fi
}

export_validates() {
	local scenario="$tmp/exported.txt"
	"$sgf" export-scenario "$1" "$scenario" && "$sgf" validate "$scenario"
}

save_checks() {
	local label="$1" sav="$2"
	step "$label save loads" "^version:" "$sgf" inspect "$sav"
	step "$label save checks" '^(unfamiliar|check):|^  (no |the |[0-9]+ (links|ids?) )' "$sgf" check "$sav"
	step "$label save round-trips" "byte-identical" "$sgf" roundtrip "$sav" "$tmp/roundtrip.sav" --check
	step "$label save exports" "^validate:" export_validates "$sav"
	info "$label save: key paths against ${against[*]}" "$sgf" shape "$sav" "${diff_args[@]}"
	info "$label save: days and hours" "$sgf" shape "$sav" --dates
}

workspace_tests() {
	SGF_REQUIRE_INSTALL=1 cargo test --workspace
}

step "build sgf" "" cargo build --release -q -p sgf-cli
sgf="target/release/sgf"
[ -x "$sgf" ] || sgf="target/release/sgf.exe"
[ -x "$sgf" ] || { printf 'no sgf binary under target/release\n' >&2; exit 1; }

step "gamedata parses" "^version:" "$sgf" gamedata

printf 'INFO  what the install and the enabled mods define that the editor cannot show\n'
"$sgf" gamedata --report | sed 's/^/      /' || true

save_checks "day-one" "$save"
if [ -n "$late" ]; then
	save_checks "late" "$late"
else
	result SKIP "late save: none given, so pass --late <sav> or set SGF_LATE_SAVE"
fi

step "workspace tests" "" workspace_tests

printf '\nsummary\n'
printf '  %s\n' "${results[@]}"
exit "$failed"

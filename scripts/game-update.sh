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
  sample save (or the ones --against names), then with the newest of
  its kind alone, late game or not, and its numbers that read as a day
  or an hour are listed. So are the places where it names a row by its
  id and that newest sample doesn't, and the paths the table of links
  lacks. The install must parse and the workspace tests must pass with
  it required. The playset report is printed and never fails.

  One PASS, FAIL, LOOK or SKIP line per step. LOOK is a save that passes
  `sgf check` with warnings, or with something the editor doesn't know.
  Exits 1 if a step failed, else 3 if one says LOOK.

  The late save comes from --late or SGF_LATE_SAVE, and without one its
  checks are skipped. testdata/*-late.sav are of past versions: load one
  in the new game and save it again.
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

# The newest sample of a kind, `late` or any other, so that a game's age doesn't read as
# something the new version dropped. The newest of all where there is none of that kind.
newest_of() {
	local match=(-v -e) found
	[ "$1" != late ] || match=(-e)
	found="$(printf '%s\n' "${against[@]}" | grep "${match[@]}" '-late\.sav$')" ||
		found="$(printf '%s\n' "${against[@]}")"
	printf '%s\n' "$found" | sort -V | tail -n 1
}

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

failed=0
looked=0
results=()

result() {
	results+=("$1  $2")
	printf '%s  %s\n' "$1" "$2"
	[ "$1" != FAIL ] || failed=1
	[ "$1" != LOOK ] || looked=1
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

check_step() {
	local name="$1" log="$tmp/check.log" verdict=PASS
	if ! "$sgf" check "$2" >"$log" 2>&1; then
		result FAIL "$name"
		tail -n 20 "$log" | sed 's/^/      /'
		return
	fi
	! grep -qE '^(validate|references): [1-9][0-9]* warning|^unfamiliar: the editor' "$log" ||
		verdict=LOOK
	result "$verdict" "$name"
	grep -E '^(validate|references|unfamiliar|check):|^  (no |the |[0-9]+ (links|ids?) )' "$log" |
		sed 's/^/      /'
}

# What the newest sample has and the save lacks, such as a key the last version brought, which
# a comparison with every sample can't show.
lacks() {
	"$sgf" shape "$1" --diff "$newest" | sed -n '/^- /p'
}

# The places that name a row by its id, a path and a table to a line. The paths the table of
# links lacks follow with a ? after the table.
links_of() {
	"$sgf" links "$1" >"$tmp/links" && sed -n 's/^\(.* -> [^ :]*\).*/\1/p' "$tmp/links" | sort
}

new_links() {
	links_of "$newest" >"$tmp/links-before" && links_of "$1" >"$tmp/links-after" &&
		comm -13 "$tmp/links-before" "$tmp/links-after"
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
	local label="$1" sav="$2" newest
	newest="$(newest_of "$label")"
	step "$label save loads" "^version:" "$sgf" inspect "$sav"
	check_step "$label save checks" "$sav"
	step "$label save round-trips" "byte-identical" "$sgf" roundtrip "$sav" "$tmp/roundtrip.sav" --check
	step "$label save exports" "^validate:" export_validates "$sav"
	info "$label save: key paths against ${against[*]}" "$sgf" shape "$sav" "${diff_args[@]}"
	info "$label save: key paths $newest has and this one lacks" lacks "$sav"
	info "$label save: what it names by id and $newest does not" new_links "$sav"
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
[ "$failed" -eq 0 ] || exit 1
[ "$looked" -eq 0 ] || exit 3

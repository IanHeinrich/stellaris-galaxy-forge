#!/usr/bin/env bash
set -uo pipefail

# Checks that the three copies of the docs-only list agree, and that every path
# a workflow or composite action names is in the repository.

cd "$(dirname "$0")/.." || exit 1

failures=0
fail() {
	printf 'FAIL: %s\n' "$1"
	failures=$((failures + 1))
}
pass() { printf 'ok: %s\n' "$1"; }

# The entries of every `paths:` or `paths-ignore:` list (key is a regex) in a file.
# A list written on the key's own line comes out whole, so it matches nothing below.
entries() {
	awk -v key="^[ \t]*($1):" '
		$0 ~ key { list = 1; sub(key, ""); sub(/^[ \t]+/, ""); if ($0 != "") print; next }
		list && /^[ \t]*#/ { next }
		list && /^[ \t]*- / { sub(/^[ \t]*- */, ""); gsub(/"/, ""); print; next }
		{ list = 0 }
	' "$2"
}

# The patterns of is_doc's case arm, spelled as a workflow filter spells them.
script_list=$(sed -n '/^is_doc() {/,/^}/s/^[[:space:]]*\(.*\)) return 0 ;;$/\1/p' scripts/docs-only.sh |
	tr '|' '\n' | tr -d ' ' | sed 's|^\*\.|**.|; s|/\*$|/**|' | LC_ALL=C sort)
[ -n "$script_list" ] || fail "no list found in scripts/docs-only.sh"
for workflow in .github/workflows/ci.yml .github/workflows/release.yml; do
	if [ "$(entries paths-ignore "$workflow" | LC_ALL=C sort)" = "$script_list" ]; then
		pass "$workflow has the docs-only list of scripts/docs-only.sh"
	else
		fail "$workflow and scripts/docs-only.sh list different documentation paths"
	fi
done

checked=0
missing() {
	fail "$1 names $2, which matches nothing"
}
for file in .github/workflows/*.yml .github/actions/*/action.yml; do
	while IFS= read -r pattern; do
		checked=$((checked + 1))
		# git matches `**` across folders only when it stands between slashes.
		glob=${pattern/#\*\*./**\/*.}
		[ -n "$(git ls-files --cached --others --exclude-standard -- ":(glob)$glob")" ] ||
			missing "$file" "$pattern"
	done < <(entries 'paths|paths-ignore' "$file")

	while IFS= read -r path; do
		checked=$((checked + 1))
		[ -e "$path" ] || missing "$file" "$path"
	done < <(
		sed -n 's/^[ -]*\(working-directory\|cache-dependency-path\|workspaces\): *\([^ ]*\).*/\2/p' "$file"
		sed -n 's/^[ -]*uses: *\(\.\/[^ ]*\).*/\1/p' "$file"
		grep -o 'scripts/[A-Za-z0-9_.-]*\.\(sh\|py\)' "$file"
	)
done
if [ "$checked" -gt 0 ]; then
	pass "$checked paths named by workflows and actions were looked up"
else
	fail "no paths found in the workflows"
fi

if [ "$failures" -ne 0 ]; then
	printf '%d failed\n' "$failures"
	exit 1
fi
printf 'all passed\n'

#!/usr/bin/env bash
set -uo pipefail

# Checks that the three copies of the docs-only list agree, and that these paths
# of the workflows and composite actions are in the repository: `paths` and
# `paths-ignore` entries, `working-directory`, `cache-dependency-path`,
# `workspaces`, local `uses`, scripts/*.sh and *.py, and the paths inside `run`
# lines listed in run_paths below. Other paths inside `run` lines, and `path`
# inputs, are not checked.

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
		list && /^[ \t]*(#|$)/ { next }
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

# Every file, as a workflow filter sees the repository: it matches files, never folders.
files=$(git ls-files --cached --others --exclude-standard)

checked=0
missing() {
	fail "$1 names $2, which matches nothing"
}
for file in .github/workflows/*.yml .github/actions/*/action.yml; do
	while IFS= read -r pattern; do
		checked=$((checked + 1))
		# `**` crosses folders and `*` does not.
		regex=$(printf '%s' "$pattern" |
			sed 's/[.+?(){}|^$]/\\&/g; s|\*\*/|\x01|g; s|\*\*|\x02|g; s|\*|[^/]*|g; s|\x01|(.*/)?|g; s|\x02|.*|g')
		grep -qE "^$regex\$" <<<"$files" ||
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
# Paths inside `run` lines that a release or a continue-on-error step reads, so
# nothing else fails when one moves: workflow, its text there, and where that is.
run_paths="
release.yml|--config src-tauri/tauri.release.conf.json|app/src-tauri/tauri.release.conf.json
release.yml|< VERSION|VERSION
ci.yml|../crates/*/src src src-tauri/src|crates/*/src
ci.yml|../crates/*/src src src-tauri/src|app/src
ci.yml|../crates/*/src src src-tauri/src|app/src-tauri/src
"
while IFS='|' read -r workflow text path; do
	[ -n "$workflow" ] || continue
	checked=$((checked + 1))
	grep -qF -- "$text" ".github/workflows/$workflow" ||
		fail "$workflow no longer says '$text'; update run_paths"
	compgen -G "$path" >/dev/null || missing "$workflow" "$path"
done <<<"$run_paths"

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

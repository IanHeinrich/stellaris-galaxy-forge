#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

# The logic lives in a module the app's tests import; see its usage for the commands.
exec node app/scripts/l10n-status.mjs "$@"

#!/usr/bin/env sh
set -eu

host=$(rustc -vV | awk '/^host:/ { print $2 }')

meta=$(cargo metadata --format-version 1 --offline --filter-platform "$host" 2>/dev/null || cargo metadata --format-version 1 --filter-platform "$host")

# On Windows, python.org installs `python` and `py` but no `python3`, and the Microsoft Store's `python3` stub only fails.
python=
for candidate in python3 python 'py -3'; do
    if $candidate -c '' >/dev/null 2>&1; then
        python=$candidate
        break
    fi
done
if [ -z "$python" ]; then
    echo "Python 3 is required to find the docs" >&2
    exit 1
fi

printf '%s' "$meta" | $python -c '
import json, os, sys
meta = json.load(sys.stdin)
for pkg in meta["packages"]:
    if pkg["name"] == "laravel-rust":
        print(os.path.join(os.path.dirname(pkg["manifest_path"]), "docs"))
        sys.exit(0)
sys.exit("laravel-rust package not found in cargo metadata")
'

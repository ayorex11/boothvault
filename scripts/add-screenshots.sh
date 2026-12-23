#!/usr/bin/env bash
# Adds the Screenshots section (docs/screenshots-section.md) to README.md, before "How it works".
# Safe to run twice: it does nothing if the section is already there.
set -euo pipefail
cd "$(dirname "$0")/.."

if grep -q '^## Screenshots' README.md; then
  echo "README.md already has a Screenshots section. Nothing to do."
  exit 0
fi
if ! grep -q '^## How it works' README.md; then
  echo "Could not find the '## How it works' heading in README.md."
  exit 1
fi
awk -v f=docs/screenshots-section.md '
  /^## How it works/ && !done { while ((getline line < f) > 0) print line; print ""; done=1 }
  { print }
' README.md > README.md.tmp && mv README.md.tmp README.md
echo "Added the Screenshots section to README.md."

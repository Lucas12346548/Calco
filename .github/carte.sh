#!/bin/sh
# Met la carte et le badge du dossier donné sur la branche "virustotal", en un seul commit.
set -e
cd "$1"
rm -f notes.md
git init -q -b virustotal
git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git add -A
git commit -qm "Analyse VirusTotal de $TAG"
git push -qf "https://x-access-token:$GH_TOKEN@github.com/$GITHUB_REPOSITORY" virustotal

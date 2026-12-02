#!/bin/sh
# Checks that every non-merge commit in BASE..HEAD carries a Signed-off-by
# trailer (Developer Certificate of Origin, https://developercertificate.org/).
# The sign-off is a statement by the contributor; it is not an identity check.
set -eu

base="${1:?usage: check-dco.sh <base-sha> <head-sha>}"
head="${2:?usage: check-dco.sh <base-sha> <head-sha>}"

missing=0
for sha in $(git rev-list --no-merges "$base..$head"); do
  if ! git log -1 --format=%B "$sha" | grep -Eq '^Signed-off-by: .+ <.+>$'; then
    echo "Missing Signed-off-by: $(git log -1 --format='%h %s' "$sha")"
    missing=1
  fi
done

if [ "$missing" -ne 0 ]; then
  echo "Add a sign-off with: git commit -s --amend (single commit) or git rebase --signoff <base>"
  exit 1
fi
echo "All commits carry a Signed-off-by trailer."

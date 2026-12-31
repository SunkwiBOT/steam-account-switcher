#!/usr/bin/env bash
# Moves a checkout of the commit a release was started from to the commit it publishes.
# usage: .github/checkout-release.sh <version> <commit>
set -euo pipefail

version="$1"
commit="$2"

# ! A dry run has no tag, and builds the commit it was started from.
if [ "$commit" = "$GITHUB_SHA" ]; then
  exit 0
fi

git fetch --quiet --no-tags --depth=2 origin "refs/tags/v$version"

# ! A tag can be moved while the release is built: only the commit this run made is built and signed.
if [ "$(git rev-parse 'FETCH_HEAD^{commit}')" != "$commit" ]; then
  echo "::error::the tag v$version is no longer the commit of this release"
  exit 1
fi

if [ "$(git rev-parse "$commit^@")" != "$GITHUB_SHA" ]; then
  echo "::error::$commit is not the version commit of $GITHUB_SHA"
  exit 1
fi

git checkout --quiet --detach "$commit"

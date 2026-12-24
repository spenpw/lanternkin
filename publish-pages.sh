#!/bin/sh
# Publishes dist/web to GitHub Pages. The gh-pages branch only ever holds the latest build, as one commit.
set -e
cd "$(dirname "$0")"
[ -f dist/web/version.txt ] && [ -f dist/web/about/index.html ] || { echo "Build first: ./build-web.sh, ./build-release.sh, python3 site/build.py" >&2; exit 1; }
touch dist/web/.nojekyll
export GIT_DIR="$PWD/.git" GIT_INDEX_FILE="$PWD/.git/pages-index"
rm -f "$GIT_INDEX_FILE"
git --work-tree=dist/web add -A -f
tree=$(git write-tree)
rm -f "$GIT_INDEX_FILE"
commit=$(git commit-tree "$tree" -m "Publish build $(cat dist/web/version.txt) from $(git rev-parse --short HEAD)")
git push -q -f origin "$commit:refs/heads/gh-pages"
echo "pushed build $(cat dist/web/version.txt)"

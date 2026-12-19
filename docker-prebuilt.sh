#!/bin/bash
# Runs inside the unofficial campcnd14/rattle image, with a volume at /src, from /work.
# Makes that image's compiler look like docker-bootstrap.sh's, then runs docker-build.sh.
#
# The image has Rattle's sources at the commit that docker-bootstrap.sh pins, but it leaves out
# rattle/third_party, where some of the logic's .antt files link to. Without it, no proved build
# works, so this fetches that folder alone at the same commit.
set -euo pipefail

commit=${RATTLE_COMMIT:?}
third_party=/src/third-party

if [ ! -d "$third_party/rattle/third_party" ]; then
  rm -rf "$third_party"
  git clone --quiet --filter=blob:none --no-checkout https://github.com/anthropics/rattle "$third_party"
  git -C "$third_party" sparse-checkout set rattle/third_party
  git -C "$third_party" checkout --quiet "$commit"
fi
ln -sfn "$third_party/rattle/third_party" /opt/rattle/rattle/third_party
dangling=$(find /opt/rattle/rattle -xtype l | head -n 1)
if [ -n "$dangling" ]; then
  echo "error: $dangling links to nothing" >&2
  exit 1
fi

# MODULE.bazel names /src/rattle/rattle.
mkdir -p /src/rattle
ln -sfn /opt/rattle/rattle /src/rattle/rattle
exec /work/docker-build.sh

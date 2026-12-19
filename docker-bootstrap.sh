#!/bin/bash
# Runs inside the rattle-toolchain image, with a volume at /src.
# Clones Rattle at $RATTLE_COMMIT and bootstraps the compiler to /src/rattle/rattle/build/rattle.
#
# Stages 4 and 5 of Rattle's bootstrap only rebuild the compiler at O3 and check that two O3
# builds match byte for byte. Unless FULL=1, this stops after stage 3, a dev build of the full
# compiler, which saves hours.
set -euo pipefail

if [ ! -d /src/rattle/.git ]; then
  git clone --filter=blob:none https://github.com/anthropics/rattle /src/rattle
fi
cd /src/rattle
git checkout --quiet "$RATTLE_COMMIT"

(cd antt && rustup show active-toolchain >/dev/null 2>&1 || rustup toolchain install)
(cd antt && rustup target add x86_64-unknown-linux-musl)

cd rattle
if [ -x build/rattle ]; then
  echo "build/rattle already exists"
  exit 0
fi
if [ "${FULL:-}" = 1 ]; then
  ./bootstrap.sh
else
  sed '/^for stage in 4 5/,$d' bootstrap.sh > build-dev.sh
  echo 'install build/stage3/rattle build/rattle && echo "The compiler is build/rattle (stage 3)."' >> build-dev.sh
  bash build-dev.sh
fi

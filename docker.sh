#!/bin/bash
# Build the Rattle port in Docker.
#
#   ./docker.sh image      build the toolchain image, rattle-toolchain
#   ./docker.sh bootstrap  bootstrap the Rattle compiler into the volume rattle-src (hours)
#   ./docker.sh build      prove and build the port, and run its tests; writes out/xml-alphabetizer
#   ./docker.sh build-prebuilt
#                          the same with the unofficial image campcnd14/rattle, in place of the bootstrap
#   ./docker.sh shell      a shell in the toolchain, with this repository at /work
#
# Rattle's checkout, its compiler and Bazel's cache live in the volume, so they last between runs.
set -euo pipefail

repo=$(cd "$(dirname "$0")" && pwd)
image=rattle-toolchain
prebuilt=${RATTLE_PREBUILT:-campcnd14/rattle:latest}
# The commit of Rattle that docker-bootstrap.sh builds, and whose sources the prebuilt image has.
commit=3237c1496bb7566637d2bacf51c67d8c984d4e56
volume=${RATTLE_VOLUME:-rattle-src}
# The container's memory limit, with no swap, so a big step is killed rather than the host running out.
memory=${RATTLE_MEMORY:-12g}

run() {
  docker run --rm --memory="$memory" --memory-swap="$memory" \
    -v "$volume:/src" -v "$repo:/work" -e HOST_IDS="$(id -u):$(id -g)" "$@"
}

case "${1:-}" in
  image)
    docker build -t "$image" "$repo"
    ;;
  bootstrap)
    run --name rattle-bootstrap "$image" /work/docker-bootstrap.sh
    ;;
  build)
    run -w /work "$image" /work/docker-build.sh
    ;;
  build-prebuilt)
    volume=${RATTLE_VOLUME:-rattle-prebuilt}
    run -w /work -e RATTLE_COMMIT="$commit" "$prebuilt" /work/docker-prebuilt.sh
    ;;
  shell)
    run -it -w /work "$image" bash
    ;;
  *)
    sed -n '2,11p' "$0" | sed 's/^# \{0,1\}//'
    exit 2
    ;;
esac

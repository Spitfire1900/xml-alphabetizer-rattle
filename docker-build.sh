#!/bin/bash
# Runs inside the rattle-toolchain image, from /work, after docker-bootstrap.sh.
# Proves and builds the port with Bazel, runs its tests, and copies the executable to out/.
set -euo pipefail

if [ ! -x /src/rattle/rattle/build/rattle ]; then
  echo "error: there is no compiler at /src/rattle/rattle/build/rattle; run 'docker.sh bootstrap' first" >&2
  exit 1
fi

# Bazel's cache goes in the volume, and no convenience links go in the repository.
bazel() {
  command bazel --output_user_root=/src/bazel "$@" --symlink_prefix=/
}

bazel build //alphabetizer //cli:xml_alphabetizer
bazel test //alphabetizer:alphabetizer_test

binary=$(bazel cquery --output=files //cli:xml_alphabetizer 2>/dev/null | head -n 1)
install -D "$(bazel info execution_root 2>/dev/null)/$binary" out/xml-alphabetizer
[ -z "${HOST_IDS:-}" ] || chown -R "$HOST_IDS" out
echo "Built out/xml-alphabetizer"

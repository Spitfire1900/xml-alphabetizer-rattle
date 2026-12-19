# Toolchain image for the Rattle port: bootstraps the Rattle compiler from source.
# The bootstrap itself runs in a container (see README.md), since it takes hours and
# writes ~10 GB, which belongs in a volume rather than an image layer.
FROM debian:trixie

RUN apt-get update && apt-get install -y --no-install-recommends \
        bash build-essential ca-certificates coreutils curl git gawk python3 xz-utils zstd \
    && rm -rf /var/lib/apt/lists/*

ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:/usr/local/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none \
    && chmod -R a+rwX /opt/rustup /opt/cargo

# Bazelisk, installed as bazel, for the "build without proofs" library step.
ARG BAZELISK_VERSION=v1.25.0
RUN curl -sSfL -o /usr/local/bin/bazel \
        https://github.com/bazelbuild/bazelisk/releases/download/${BAZELISK_VERSION}/bazelisk-linux-amd64 \
    && chmod +x /usr/local/bin/bazel

# The Rattle monorepo, pinned. Cloned at run time into /src (a volume) by bootstrap.sh below.
ARG RATTLE_COMMIT=3237c1496bb7566637d2bacf51c67d8c984d4e56
ENV RATTLE_COMMIT=${RATTLE_COMMIT}
WORKDIR /src

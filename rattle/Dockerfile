# The Rattle toolchain for this lab: x86-64 Linux, Rust, Bazel and the GNU
# tools that Rattle's bootstrap needs. Rattle has no binary release, so its
# compiler is built from source inside a container from this image (Rattle
# estimates 4-6 hours on 12 x86 cores and 32 GiB; about 3 hours here, emulated
# on an Apple M4 Max with 16 CPUs and 48 GiB).
#
#   docker build --platform linux/amd64 -t proofgap-rattle rattle
#   docker volume create rattle-work
#   docker run --rm -it --platform linux/amd64 -v rattle-work:/opt/rattle -v "$PWD":/lab proofgap-rattle bootstrap
#   docker run --rm -it --platform linux/amd64 -v rattle-work:/opt/rattle -v "$PWD":/lab proofgap-rattle /lab/rattle/run.sh
#
# The volume keeps the bootstrapped compiler, so the last line can be re-run.
FROM ubuntu:24.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl git python3 bash coreutils gawk findutils \
      file unzip zip xz-utils pkg-config \
    && rm -rf /var/lib/apt/lists/*
RUN curl -fsSL -o /usr/local/bin/bazel \
      https://github.com/bazelbuild/bazelisk/releases/download/v1.27.0/bazelisk-linux-amd64 \
    && chmod +x /usr/local/bin/bazel
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal

# The Rattle research preview that this lab was built and checked with.
ARG RATTLE_COMMIT=3237c1496bb7566637d2bacf51c67d8c984d4e56
RUN printf '%s\n' '#!/bin/bash' 'set -euo pipefail' \
      '[ -x /opt/rattle/rattle/build/rattle ] && { echo "already bootstrapped"; exit 0; }' \
      'git clone https://github.com/anthropics/rattle /opt/rattle.tmp' \
      "git -C /opt/rattle.tmp checkout ${RATTLE_COMMIT}" \
      'cp -a /opt/rattle.tmp/. /opt/rattle/ && rm -rf /opt/rattle.tmp' \
      'cd /opt/rattle/antt && rustup toolchain install && rustup target add x86_64-unknown-linux-musl' \
      'cd /opt/rattle/rattle && ./bootstrap.sh' \
      > /usr/local/bin/bootstrap && chmod +x /usr/local/bin/bootstrap
WORKDIR /lab

FROM rust:1.97.1-bookworm

ARG CARGO_LLVM_COV_VERSION=0.8.7

RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        ca-certificates \
        ffmpeg \
        fonts-noto-cjk \
        fonts-noto-color-emoji \
        libegl1-mesa-dev \
        libwayland-dev \
        libx11-dev \
        libxcursor-dev \
        libxi-dev \
        libxkbcommon-dev \
        libxkbcommon-x11-dev \
        libxrandr-dev \
        mesa-vulkan-drivers \
        pkg-config \
        xauth \
        xfonts-base \
        xvfb \
    && rm -rf /var/lib/apt/lists/*

RUN rustup component add llvm-tools-preview \
    && cargo install cargo-llvm-cov --version "${CARGO_LLVM_COV_VERSION}" --locked

# 実行時に外部へ接続せず、配布側で公開されたアーキテクチャ別のハッシュを照合する。
RUN set -eu; \
    case "$(uname -m)" in \
        aarch64) sum=cacd62d3ca19167f6ab9a0aeb571bef7b1da368ef008817f3f40074ffa5aceb0 ;; \
        x86_64) sum=4b3f16ecc0fb2062961848ec79443fe1a925be80b9d1f9a6985a4fbd839e357c ;; \
        *) exit 0 ;; \
    esac; \
    asset="sccache-v0.22.0-$(uname -m)-unknown-linux-musl"; \
    curl -fsSL --retry 3 "https://github.com/mozilla/sccache/releases/download/v0.22.0/$asset.tar.gz" -o /tmp/cache.tgz; \
    echo "$sum  /tmp/cache.tgz" | sha256sum --check -; \
    tar -xzf /tmp/cache.tgz -C /usr/local/bin --strip-components=1 "$asset/sccache"; \
    rm /tmp/cache.tgz; \
    sccache --version

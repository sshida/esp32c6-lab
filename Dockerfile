# rust, esp-idf
FROM espressif/idf:v6.1.1

ENV DEBIAN_FRONTEND=noninteractive \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH="/usr/local/cargo/bin:${PATH}"

RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    clang \
    libclang-dev \
    llvm-dev \
    pkg-config \
    libudev-dev \
    python3-serial \
    jq \
    && rm -rf /var/lib/apt/lists/*

# Rust (riscv32imc-esp-espidf は nightly/src が必要になる場合が多い)
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none \
    && rustup toolchain install nightly --component rust-src \
    && cargo install --locked espflash cargo-espflash ldproxy \
    && rm -rf /usr/local/cargo/registry/cache

RUN echo "source /opt/esp/idf/export.sh > /dev/null 2>&1" >> /root/.bashrc

WORKDIR /workspace
CMD ["/bin/bash"]

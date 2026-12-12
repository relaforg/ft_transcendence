# syntax=docker/dockerfile:1

# ---- dev : recompile et relance à chaque modification de src/ ou Cargo.toml ----
FROM rust:1-slim-trixie AS dev
RUN cargo install --locked watchexec-cli
RUN rustup component add clippy
ENV RUSTC_WORKSPACE_WRAPPER=clippy-driver
# Après l'install : changer d'UID ne relance pas la longue compilation de watchexec.
ARG UID=1000
ARG GID=1000
ENV CARGO_HOME=/cargo HOME=/tmp
RUN mkdir -p /cargo/registry /app/target && chown -R "$UID:$GID" /cargo /app
USER $UID:$GID
WORKDIR /app
EXPOSE 8080
CMD ["watchexec", "--restart", "--watch", "src", "--watch", "Cargo.toml", "--watch", "migration", "--", "cargo", "run"]

# ---- build : binaire release ----
FROM rust:1-slim-trixie AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migration ./migration
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/back /usr/local/bin/back

# ---- prod : uniquement le binaire, sans toolchain Rust ----
FROM debian:trixie-slim AS prod
RUN useradd --system --no-create-home app
COPY --from=build /usr/local/bin/back /usr/local/bin/back
USER app
ENV PORT=8080
EXPOSE 8080
CMD ["back"]

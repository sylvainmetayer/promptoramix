# Build et exécution sur la même Debian (bookworm) : même glibc des deux côtés.
# Images épinglées par digest (Renovate les met à jour). Le compilateur est celui de
# rust-toolchain.toml, comme en CI : rustup y ajoute clippy, rustfmt et llvm-tools au
# build, et télécharge la version demandée si l'image en porte une autre.
FROM rust:1.100.1-slim-bookworm@sha256:47145dcd375f5f2a29b245a79009b5a341c6001cf42e9bff5f5e5ab9f4abf16a AS build
WORKDIR /app
# flip (Hetzner cx23) et tout x86-64 récent : popcnt matériel pour count_ones.
ENV RUSTFLAGS="-C target-cpu=x86-64-v2"
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
COPY src src
RUN cargo build --release --locked --bin linkx-server

FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
COPY --from=build /app/target/release/linkx-server /usr/local/bin/linkx-server
ENV PORT=8080
EXPOSE 8080
USER nobody
CMD ["linkx-server"]

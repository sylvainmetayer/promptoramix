# Build et exécution sur la même Debian (bookworm) : même glibc des deux côtés.
# Images épinglées par digest (Renovate les met à jour). Le compilateur est celui de
# rust-toolchain.toml, comme en CI : rustup y ajoute clippy, rustfmt et llvm-tools au
# build, et télécharge la version demandée si l'image en porte une autre.
FROM rust:1.100.1-slim-bookworm@sha256:47145dcd375f5f2a29b245a79009b5a341c6001cf42e9bff5f5e5ab9f4abf16a AS build
WORKDIR /app
# Deux binaires, même source : x86-64-v3 (AVX2, BMI2, LZCNT : 8 % de temps en moins
# sur la recherche, mêmes nœuds et mêmes scores) et x86-64-v2 (popcnt matériel) pour
# un hôte qui n'aurait pas ces instructions ; docker-entrypoint.sh choisit au démarrage.
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
COPY src src
RUN RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release --locked --bin linkx-server \
 && cp target/release/linkx-server /linkx-server-v3 \
 && RUSTFLAGS="-C target-cpu=x86-64-v2" cargo build --release --locked --bin linkx-server \
 && cp target/release/linkx-server /linkx-server-v2

FROM debian:bookworm-slim@sha256:8fc23199a66929a35c183c2592c022cd5a99f07fd512fc0e1b9cee4b7329fe2c
COPY --from=build /linkx-server-v2 /linkx-server-v3 /usr/local/bin/
COPY --chmod=755 docker-entrypoint.sh /usr/local/bin/docker-entrypoint.sh
ENV PORT=8080
EXPOSE 8080
USER nobody
CMD ["docker-entrypoint.sh"]

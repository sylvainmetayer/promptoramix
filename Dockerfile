# Build et exécution sur la même Debian (bookworm) : même glibc des deux côtés.
# Images épinglées par digest (Renovate les met à jour). Le compilateur est celui de
# rust-toolchain.toml, comme en CI : rustup y ajoute clippy, rustfmt et llvm-tools au
# build, et télécharge la version demandée si l'image en porte une autre.
FROM rust:1.100.1-slim-bookworm@sha256:e7e97f5b70b6b2ddad4aa07a235d2cf56863618ea254483aebf9e93fbac6f3bc AS build
WORKDIR /app
# flip (Hetzner cx23) et tout x86-64 récent : popcnt matériel pour count_ones.
ENV RUSTFLAGS="-C target-cpu=x86-64-v2"
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
COPY src src
RUN cargo build --release --locked --bin linkx-server

FROM debian:bookworm-slim@sha256:e67eeead736ff7bbe258ef088bff683635c561b1fcfefad0806c1df4ab49ce0e
COPY --from=build /app/target/release/linkx-server /usr/local/bin/linkx-server
ENV PORT=8080
EXPOSE 8080
USER nobody
CMD ["linkx-server"]

# Adytum container image: builds from source (no GitHub release download).
FROM rust:1.85-slim AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p adytum-cli

FROM debian:stable-slim
COPY --from=build /src/target/release/adytum /usr/local/bin/adytum
COPY --from=build /src/stdlib /usr/local/share/adytum/stdlib
COPY --from=build /src/LICENSE /usr/local/share/adytum/LICENSE
ENTRYPOINT ["/usr/local/bin/adytum"]

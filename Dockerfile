# Adytum container image: self-contained CLI + stdlib (scratch-like, static)
FROM alpine:3.20 AS stage
ARG ADYTUM_VERSION=1.0.0
RUN apk add --no-cache curl tar
WORKDIR /dist
RUN curl -fsSL -o adytum.tar.gz \
    "https://github.com/ntars/adytum/releases/download/${ADYTUM_VERSION}/adytum-Linux-X64.tar.gz" \
    && tar xzf adytum.tar.gz

FROM scratch
COPY --from=stage /dist/adytum-Linux-X64/adytum /usr/local/bin/adytum
COPY --from=stage /dist/adytum-Linux-X64/stdlib /usr/local/share/adytum/stdlib
COPY --from=stage /dist/adytum-Linux-X64/LICENSE /usr/local/share/adytum/LICENSE
ENTRYPOINT ["/usr/local/bin/adytum"]

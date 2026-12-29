FROM node:22-alpine AS ui
RUN --mount=type=bind,source=frontend,target=/src \
    --mount=type=secret,id=ca,target=/etc/ssl/certs/ca-certificates.crt \
    cp -R /src /ui && cd /ui && \
    NODE_EXTRA_CA_CERTS=/etc/ssl/certs/ca-certificates.crt npm ci --no-audit && npm run build

FROM alpine:3.24 AS backend
RUN --mount=type=bind,source=api-rust,target=/src \
    --mount=type=secret,id=ca,target=/etc/ssl/certs/ca-certificates.crt \
    apk add --no-cache cargo gcc musl-dev && \
    cargo build --locked --release --manifest-path /src/Cargo.toml --target-dir /build && \
    cp /build/release/tody /tody

FROM alpine:3.24
WORKDIR /app
RUN --mount=type=secret,id=ca,target=/etc/ssl/certs/ca-certificates.crt apk add --no-cache libgcc && mkdir data && chown 10001 data
COPY --from=ui /ui/dist ./frontend/dist
COPY --from=backend /tody /usr/local/bin/tody
ENV TODY_ADDR=0.0.0.0:3000
USER 10001
EXPOSE 3000
CMD ["tody"]

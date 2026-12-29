FROM node:26-alpine@sha256:5f34ae846dc28d3666d2929d94301a3cf79ca946c36f467525ee869dfb171e33 AS ui
RUN --mount=type=bind,source=frontend,target=/src \
    --mount=type=secret,id=ca,target=/etc/ssl/certs/ca-certificates.crt \
    cp -R /src /ui && cd /ui && \
    NODE_EXTRA_CA_CERTS=/etc/ssl/certs/ca-certificates.crt npm ci --no-audit --ignore-scripts && npm run build

FROM alpine:3.24@sha256:f59abe656b692d901e184be3445e084786602108599d2a51d229c0f5a48c71bf AS backend
RUN --mount=type=bind,source=api,target=/src \
    --mount=type=secret,id=ca,target=/etc/ssl/certs/ca-certificates.crt \
    apk add --no-cache cargo=1.96.1-r0 gcc=15.2.0-r5 musl-dev=1.2.6-r3 && \
    cargo build --locked --release --manifest-path /src/Cargo.toml --target-dir /build && \
    cp /build/release/tody /tody

FROM alpine:3.24@sha256:f59abe656b692d901e184be3445e084786602108599d2a51d229c0f5a48c71bf
WORKDIR /app
RUN --mount=type=secret,id=ca,target=/etc/ssl/certs/ca-certificates.crt apk add --no-cache libgcc=15.2.0-r5 && mkdir data && chown 10001 data
COPY --from=ui /ui/dist ./frontend/dist
COPY --from=backend /tody /usr/local/bin/tody
ENV TODY_ADDR=0.0.0.0:3000
USER 10001
EXPOSE 3000
CMD ["tody"]

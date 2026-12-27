FROM node:26-slim AS assets
WORKDIR /app
COPY package.json package-lock.json .npmrc ./
RUN npm ci
COPY . .
RUN npm run build

FROM rust:1.99-slim-trixie AS binary
RUN apt-get update && apt-get install -y --no-install-recommends build-essential cmake pkg-config
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked && cp target/release/ferrum /ferrum

FROM debian:trixie-slim
# `postgresql-client` trae el pg_dump de las copias; su versión no puede ser menor que la del servidor.
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl postgresql-client tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --home-dir /app ferrum
WORKDIR /app
COPY --from=binary /ferrum ./ferrum
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
COPY lang ./lang
COPY docs ./docs
COPY --chown=ferrum storage ./storage
USER ferrum
ENV APP_ENV=production APP_DEBUG=false APP_LOCALE=es APP_FALLBACK_LOCALE=es SERVER_HOST=0.0.0.0 SERVER_PORT=8000 LOG_FORMAT=json
EXPOSE 8000
# El mismo binario sirve la web, `queue:work`, `schedule:work` y `migrate --force`.
ENTRYPOINT ["./ferrum"]

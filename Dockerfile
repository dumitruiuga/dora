FROM rust:1.88-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo generate-lockfile
COPY static ./static
RUN cargo build --release

FROM alpine:3.20
RUN apk add --no-cache ca-certificates smartmontools
COPY --from=builder /app/target/release/dora /usr/local/bin/dora
ENV PORT=8888
EXPOSE 8888
USER root
ENTRYPOINT ["dora"]

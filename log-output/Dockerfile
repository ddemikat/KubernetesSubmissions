FROM rust:1.98 AS builder

WORKDIR /usr/src/log-output

COPY . .

RUN cargo install --path .

FROM debian:bookworm-slim

COPY --from=builder /usr/local/cargo/bin/log-output /usr/local/bin/log-output

CMD ["/usr/local/bin/log-output"]
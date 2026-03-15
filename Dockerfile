FROM rust:bookworm AS builder
WORKDIR /usr/src/rembot
RUN apt-get update; \
    apt-get install -y --no-install-recommends \
        build-essential \
        python3-dev \
        cmake
COPY . .
RUN cargo build --release

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /usr/src/rembot/target/release/rembot /rembot
CMD ["/rembot"]

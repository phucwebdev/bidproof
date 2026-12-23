# syntax=docker/dockerfile:1
# Bước 1: biên dịch. Tầng phụ thuộc được giữ lại khi chỉ sửa mã nguồn.
FROM rust:1-slim-bookworm AS bien_dich
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked && rm -rf src target/release/deps/bidproof* target/release/deps/libbidproof*
COPY src src
COPY templates templates
COPY static static
COPY migrations migrations
COPY du_lieu_mau du_lieu_mau
COPY du_lieu_cong_khai du_lieu_cong_khai
RUN cargo build --release --locked

# Bước 2: chạy. Ảnh distroless, không có shell, chạy bằng người dùng không phải root.
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=bien_dich /app/target/release/bidproof /usr/local/bin/bidproof
ENV HOST=0.0.0.0 PORT=8000 RUST_LOG=bidproof=info,tower_http=info
EXPOSE 8000
ENTRYPOINT ["/usr/local/bin/bidproof"]

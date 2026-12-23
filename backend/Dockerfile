# syntax=docker/dockerfile:1.7
# Bước 1: biên dịch. Cache mount giữ registry và target giữa các lần dựng,
# nên chỉ sửa mã nguồn thì không phải tải và biên dịch lại thư viện.
FROM rust:1-slim-bookworm AS bien_dich
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src src
COPY templates templates
COPY static static
COPY migrations migrations
COPY du_lieu_mau du_lieu_mau
COPY du_lieu_cong_khai du_lieu_cong_khai
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    cargo build --release --locked --bin bidproof \
    && cp target/release/bidproof /bidproof

# Bước 2: chạy. Ảnh distroless, không có shell, chạy bằng người dùng không phải root (uid 65532).
FROM gcr.io/distroless/cc-debian12:nonroot
ARG GIT_SHA=dev
LABEL org.opencontainers.image.title="bidproof" \
      org.opencontainers.image.description="Kiểm tra hồ sơ dự thầu" \
      org.opencontainers.image.revision="${GIT_SHA}"
COPY --from=bien_dich /bidproof /usr/local/bin/bidproof
ENV HOST=0.0.0.0 PORT=8000 RUST_LOG=bidproof=info,tower_http=info
EXPOSE 8000
USER 65532:65532
HEALTHCHECK --interval=15s --timeout=5s --start-period=20s --retries=3 \
    CMD ["/usr/local/bin/bidproof", "kiem-tra-song"]
ENTRYPOINT ["/usr/local/bin/bidproof"]

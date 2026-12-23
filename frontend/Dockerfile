# syntax=docker/dockerfile:1.7
# Bước 1: cài thư viện. Chỉ chạy lại khi package.json hoặc pnpm-lock.yaml đổi.
FROM node:22-bookworm-slim AS thu_vien
WORKDIR /app
RUN npm install -g pnpm@10 --no-fund --no-audit
COPY package.json pnpm-lock.yaml ./
RUN --mount=type=cache,id=pnpm,target=/root/.local/share/pnpm/store \
    pnpm install --frozen-lockfile

# Bước 2: dựng bản standalone.
FROM thu_vien AS dung
COPY . .
ENV NEXT_TELEMETRY_DISABLED=1 NEXT_OUTPUT=standalone
RUN pnpm build

# Bước 3: chạy. Distroless Node, không shell, người dùng không phải root (uid 65532).
FROM gcr.io/distroless/nodejs22-debian12:nonroot
WORKDIR /app
ARG GIT_SHA=dev
LABEL org.opencontainers.image.title="bidproof-frontend" \
      org.opencontainers.image.description="Giao diện Next.js của BidProof" \
      org.opencontainers.image.revision="${GIT_SHA}"
ENV NODE_ENV=production NEXT_TELEMETRY_DISABLED=1 HOSTNAME=0.0.0.0 PORT=3000 \
    BIDPROOF_API=http://backend:8000
COPY --from=dung --chown=65532:65532 /app/.next/standalone ./
COPY --from=dung --chown=65532:65532 /app/.next/static ./.next/static
COPY --from=dung --chown=65532:65532 /app/public ./public
USER 65532:65532
EXPOSE 3000
HEALTHCHECK --interval=15s --timeout=5s --start-period=20s --retries=3 \
    CMD ["/nodejs/bin/node", "-e", "fetch('http://127.0.0.1:3000/').then(r=>process.exit(r.status<500?0:1),()=>process.exit(1))"]
CMD ["server.js"]

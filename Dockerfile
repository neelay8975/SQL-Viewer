# --- Stage 1: build frontend ---
FROM node:22-alpine AS frontend
WORKDIR /app/frontend
COPY frontend/package.json frontend/package-lock.json* ./
RUN npm install --no-audit --no-fund
COPY frontend/ ./
RUN npm run build

# --- Stage 2: build Rust binary (bundled SQLite needs a C toolchain) ---
FROM rust:1-slim AS backend
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends gcc libc6-dev pkg-config && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock* ./
COPY src/ ./src/
COPY --from=frontend /app/frontend/dist ./frontend/dist
RUN cargo build --release && cp target/release/sqlite-viewer /app/sqlite-viewer-bin

# --- Stage 3: slim runtime ---
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=backend /app/sqlite-viewer-bin ./sqlite-viewer
ENV HOST=0.0.0.0 PORT=3000 UPLOAD_DIR=/tmp/sqlite-viewer-uploads
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=3s CMD curl -sf http://127.0.0.1:3000/health || exit 1
CMD ["./sqlite-viewer"]

# === Build Stage ===
FROM rust:latest AS builder

# Install dependencies needed for Trunk
RUN apt-get update && apt-get install -y \
    libssl-dev \
    pkg-config \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Install the wasm32 target
RUN rustup target add wasm32-unknown-unknown

# Install Trunk for the frontend
RUN cargo install trunk

# Set working directory
WORKDIR /linkr

# Copy project files
COPY . .

# Build the backend
RUN cargo build --release --package backend

# Build the frontend, using the dist output path
WORKDIR /linkr/frontend
RUN trunk build --release --dist ../dist

# Run the code_gen script to populate Redis
WORKDIR /linkr/code_gen
RUN cargo run --release --package code_gen

# === Runtime Stage (Distroless) ===
FROM gcr.io/distroless/cc

# Set working directory
WORKDIR /linkr

# Copy compiled backend binary
COPY --from=builder /linkr/target/release/backend /linkr/backend

# Copy frontend build output (which is now in the parent directory)
COPY --from=builder /linkr/dist /linkr/frontend_dist

# Expose the port your backend uses
EXPOSE 8080

# Run the backend
CMD ["/linkr/backend"]


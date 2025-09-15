# Stage 1: Build the Rust application
FROM rust:1.88.0-buster as builder

WORKDIR /usr/src/auth-service

# Copy and build dependencies first to leverage Docker's layer cache
COPY Cargo.toml Cargo.lock ./
RUN mkdir src/ && touch src/lib.rs && cargo fetch

# Copy the rest of the source code and build the application
COPY . .
RUN cargo build --release

# Stage 2: Create the final, lean image
FROM debian:buster-slim

# Install ca-certificates for secure connections (HTTPS)
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/local/bin

# Copy the compiled executable from the builder stage
COPY --from=builder /usr/src/auth-service/target/release/auth-service .

# Expose the port our service will listen on
EXPOSE 8000

# Run the executable
CMD ["./auth-service"]
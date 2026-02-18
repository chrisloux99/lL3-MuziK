#!/bin/bash
# Build script for Vercel - Rust/Trunk project

echo "📦 Installing Rust toolchain..."
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source $HOME/.cargo/env

echo "📦 Installing Trunk..."
cargo install trunk --locked

echo "🔨 Building project with Trunk..."
trunk build --release

echo "✅ Build complete!"
ls -la dist/

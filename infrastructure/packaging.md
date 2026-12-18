# Packaging for HOPSMITH

## Overview

This document outlines the packaging process for HOPSMITH, ensuring that the suite can be easily deployed in air-gapped and networked environments. The packaging process includes building, testing, and distributing the software.

## Build Process

### Prerequisites

- **Operating System**: Linux-based systems are preferred, with Ubuntu 20.04 LTS recommended.
- **Dependencies**: Install the required dependencies as specified in the [runtime configuration](runtime.md).
- **Rust**: Install Rust 1.58 or later for compiling Rust-based components.

### Steps

1. **Clone Repository**: Clone the HOPSMITH repository from the source.
   ```sh
   git clone https://github.com/example/hopsmith.git
   cd hopsmith
   ```

2. **Install Dependencies**: Install all required dependencies using the package manager.
   ```sh
   sudo apt-get update
   sudo apt-get install -y build-essential libssl-dev pkg-config
   ```

3. **Compile Rust Code**: Use `cargo build --release` to compile Rust-based components.
   ```sh
   cargo build --release
   ```

4. **Package**: Package the compiled binaries and configuration files into a tarball or similar format for easy deployment.
   ```sh
   tar -czvf hopsmith-release.tar.gz target/release/ bitcoin.conf hopsmith.conf
   ```

## Deployment

### Air-Gapped Environment

1. **Transfer to Air-Gapped Environment**: Transfer the packaged binaries to the air-gapped environment using secure methods (e.g., USB drive).
   ```sh
   scp hopsmith-release.tar.gz user@air-gapped-env:/path/to/destination
   ```

2. **Extract and Configure**: Extract the tarball and configure the environment variables and configuration files.
   ```sh
   tar -xzvf hopsmith-release.tar.gz
   export BITCOIN_DATA=/path/to/bitcoin/data
   export HOPSMITH_DATA=/path/to/hopsmith/data
   ```

3. **Start Services**: Start Bitcoin Core and HOPSMITH services using the provided scripts.
   ```sh
   ./start_bitcoin.sh
   ./start_hopsmith.sh
   ```

### Networked Environment

1. **Transfer to Networked Environment**: Transfer the packaged binaries to the networked environment using secure methods.
   ```sh
   scp hopsmith-release.tar.gz user@networked-env:/path/to/destination
   ```

2. **Extract and Configure**: Extract the tarball and configure the environment variables and configuration files.
   ```sh
   tar -xzvf hopsmith-release.tar.gz
   export BITCOIN_DATA=/path/to/bitcoin/data
   export HOPSMITH_DATA=/path/to/hopsmith/data
   ```

3. **Start Services**: Start Bitcoin Core and HOPSMITH services using the provided scripts.
   ```sh
   ./start_bitcoin.sh
   ./start_hopsmith.sh
   ```

## Documentation

- **User Guide**: Provide detailed documentation for users, including setup instructions, usage, and troubleshooting.
- **Developer Guide**: Provide documentation for developers, including code structure, build instructions, and contributing guidelines.

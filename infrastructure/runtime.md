# Runtime Configuration for HOPSMITH

## Overview

HOPSMITH is designed to run in an air-gap environment, ensuring maximum privacy and security. This document outlines the runtime configuration requirements for the suite.

## Environment Requirements

1. **Operating System**: Linux-based systems are preferred due to their flexibility and security features. Specifically, Ubuntu 20.04 LTS is recommended.
2. **Hardware**: 
   - CPU: Minimum 4 cores, preferably with AES-NI support.
   - RAM: Minimum 8GB, 16GB recommended.
   - Storage: Minimum 1TB SSD, 2TB recommended.
3. **Network**: 
   - Air-gapped deployment is the reference setup. If network access is necessary, ensure it is strictly controlled and monitored.
4. **Power Supply**: Reliable power supply with backup (UPS) to avoid data corruption during power outages.

## Runtime Environment

### Dependencies

- **Bitcoin Core**: Version 24.0 or later for blockchain synchronization.
- **Rust**: Version 1.58 or later for executing Rust-based components.
- **Other Libraries**: TBA (to be added based on specific component requirements)

### Configuration Files

- **bitcoin.conf**: Configuration file for Bitcoin Core.
- **hopsmith.conf**: Configuration file for HOPSMITH-specific settings.

### Environment Variables

- **BITCOIN_DATA**: Path to Bitcoin Core data directory.
- **HOPSMITH_DATA**: Path to HOPSMITH data directory.

## Packaging

### Build Process

1. **Clone Repository**: Clone the HOPSMITH repository from the source.
2. **Build Dependencies**: Install all required dependencies using the package manager.
3. **Compile Rust Code**: Use `cargo build --release` to compile Rust-based components.
4. **Package**: Package the compiled binaries and configuration files into a tarball or similar format for easy deployment.

### Deployment

1. **Transfer to Air-Gapped Environment**: Transfer the packaged binaries to the air-gapped environment using secure methods (e.g., USB drive).
2. **Extract and Configure**: Extract the tarball and configure the environment variables and configuration files.
3. **Start Services**: Start Bitcoin Core and HOPSMITH services using the provided scripts.

## Operational Foundations

### Monitoring

- **Logs**: Monitor log files for any errors or unusual activity.
- **Performance**: Use system monitoring tools to track resource usage and performance.

### Maintenance

- **Updates**: Regularly update Bitcoin Core and HOPSMITH components to the latest stable versions.
- **Backups**: Perform regular backups of critical data directories.
- **Security**: Keep the system and all dependencies up to date with security patches.

### Documentation

- **User Guide**: Provide detailed documentation for users, including setup instructions, usage, and troubleshooting.
- **Developer Guide**: Provide documentation for developers, including code structure, build instructions, and contributing guidelines.

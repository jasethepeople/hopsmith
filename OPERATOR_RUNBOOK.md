# HOPSMITH Operator Runbook

## Overview
This document provides step-by-step instructions for operators to plan and execute Bitcoin transactions using HOPSMITH. It covers setup, configuration, and operational procedures to ensure secure and privacy-preserving operations.

## Setup

### Prerequisites
- Rust toolchain installed (stable version recommended).
- Basic understanding of Bitcoin operations and privacy considerations.

### Installation
1. Clone the repository:
   ```bash
   git clone https://github.com/your-repo/hopsmith.git
   cd hopsmith
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

3. Run HOPSMITH:
   ```bash
   ./target/release/hopsmith
   ```

## Configuration

### User Interface (UI)
- **Access:** Open the UI in a web browser by navigating to `http://localhost:8080`.
- **Settings:** Configure user settings, including wallets and transaction preferences.

### Heuristic Engine
- **Configuration:** Set heuristic parameters and thresholds in the configuration file (`config.toml`).
- **Example:**
  ```toml
  [heuristic]
  chain_of_titles_threshold = 0.75
  cluster_analysis_threshold = 0.80
  transaction_volume_threshold = 100000
  time_based_threshold = 3600
  geolocation_threshold = 50
  ```

### Data Storage
- **Configuration:** Set database connection parameters in the configuration file (`config.toml`).
- **Example:**
  ```toml
  [database]
  path = "data/hopsmith.db"
  ```

### Air-gap Interface
- **Configuration:** Set air-gap interface parameters in the configuration file (`config.toml`).
- **Example:**
  ```toml
  [airgap]
  interface = "usb"
  mount_point = "/mnt/usb"
  ```

## Operational Procedures

### Planning Transactions
1. **Input Transaction Details:**
   - Enter transaction details, including recipient addresses and amounts, in the UI.

2. **Generate Transaction Plan:**
   - Click the "Plan Transaction" button to generate an optimal transaction plan based on heuristic analysis.

3. **Review Transaction Plan:**
   - Review the generated transaction plan to ensure it meets your privacy requirements.

### Executing Transactions
1. **Prepare Air-gap Environment:**
   - Ensure the air-gap environment is set up and ready for execution.

2. **Transfer Data to Air-gap:**
   - Use the Air-gap Interface to transfer the transaction plan to the air-gap environment.

3. **Execute Transaction:**
   - Execute the transaction in the air-gap environment using the Execution Module.

### Monitoring and Maintenance
1. **Monitor System Activity:**
   - Continuously monitor system activity for suspicious behavior using the Monitoring Module.

2. **Update Configuration:**
   - Regularly update configuration parameters to ensure optimal performance and security.

3. **Backup Data:**
   - Perform regular backups of transaction data and configurations to prevent data loss.

## Conclusion
This operator runbook provides step-by-step instructions for planning and executing Bitcoin transactions using HOPSMITH. By following these procedures, operators can ensure secure and privacy-preserving operations.

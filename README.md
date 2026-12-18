# HOPSMITH

## Overview
HOPSMITH is a self-hosted, air-gap-capable Bitcoin privacy operations suite designed for high-net-worth individuals, family offices, and their technical handlers. It plans and executes on-chain transactions to maximize privacy by leveraging sophisticated heuristic analysis.

## Features
- **Privacy Planning:** Optimize transaction strategies to minimize traceability.
- **Heuristic Analysis:** Identify and mitigate privacy risks using advanced heuristics.
- **Air-gap Support:** Operate without internet connection for enhanced security.
- **Reproducible Builds:** Ensure consistent and secure software deployment.
- **Documentation:** Comprehensive guides and resources for operators.

## Getting Started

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

## Documentation
- [THREATMODEL.md](THREATMODEL.md): Security threat model and risk assessment.
- [ARCHITECTURE.md](ARCHITECTURE.md): System architecture overview.
- [HEURISTICS.md](HEURISTICS.md): Catalog of heuristics with rationale and citations.
- [OPERATOR_RUNBOOK.md](OPERATOR_RUNBOOK.md): Step-by-step guide for operators.
- [REPRODUCIBLE_BUILD.md](REPRODUCIBLE_BUILD.md): Instructions for reproducible builds.

## Contributing
Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License
HOPSMITH is licensed under the MIT License. See [LICENSE](LICENSE) for more information.

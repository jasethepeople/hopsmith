# Threat Model for HOPSMITH

## Assumptions
- The user of HOPSMITH understands the importance of security and privacy.
- The user takes necessary precautions to secure their device, including using a strong password, keeping the software up to date, and using air-gap mode when necessary.

## Threat Agents
1. **Passive Chain Observer**
   - Can monitor transactions on the blockchain.
   - Cannot see transaction metadata or private keys.
2. **Heuristic Vendor with KYC Seeds**
   - Uses heuristics to cluster addresses.
   - Has access to KYC information linked to some addresses.
3. **Hostile Backend**
   - Controls the backend services that HOPSMITH relies on.
   - Can attempt to manipulate data or inject malicious code.
4. **Hostile Exchange**
   - Controls exchanges where the user may deposit or withdraw funds.
   - Can track user activity on the exchange.
5. **Physical Device Seizure**
   - The user's device could be seized by an adversary.
   - The adversary can attempt to extract sensitive information from the device.
6. **Malicious Dependency**
   - Dependencies used by HOPSMITH could be compromised.
   - The adversary can inject malicious code into dependencies.

## Mitigations
1. **Tor**
   - Use Tor to anonymize network traffic.
   - This makes it harder for a passive chain observer to link transactions to the user.
2. **Air-gap Mode**
   - Allow the user to operate HOPSMITH in an air-gapped environment.
   - This prevents any network traffic from being monitored.
3. **Signed Updates**
   - Use signed updates to ensure that the software is not tampered with.
   - This prevents a hostile backend from injecting malicious code.
4. **`cargo-audit` in CI**
   - Run `cargo-audit` in continuous integration to check for vulnerabilities in dependencies.
   - This helps identify and mitigate malicious dependencies.
5. **No `unsafe` without a `// SAFETY:` note**
   - Use `unsafe` only when absolutely necessary and document the reasons.
   - This reduces the risk of introducing undefined behavior.
6. **Panic Hook that Redacts Secrets**
   - Implement a custom panic hook that redacts sensitive information before displaying the panic message.
   - This prevents secrets from being leaked in panic messages.
7. **`cargo clippy -- -D warnings` and `cargo-audit` clean**
   - Run `cargo clippy` with warnings treated as errors and `cargo-audit` to ensure clean code.
   - This helps catch potential issues early in the development process.

## Security Model
- HOPSMITH is designed to be a self-hosted, air-gap-capable Bitcoin privacy operations suite.
- It uses advanced cryptographic techniques, such as Taproot, to enhance privacy.
- The software is built with security and privacy in mind, following best practices and industry standards.

use bitcoin::absolute::LockTime;
use bitcoin::key::XOnlyPublicKey;
use bitcoin::psbt::Psbt;
use bitcoin::secp256k1::{All, Secp256k1, SecretKey};
use bitcoin::transaction::Version;
use bitcoin::{Address, Amount, OutPoint, PublicKey, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Witness};
use rand::Rng;

#[derive(Debug, Clone)]
pub enum PrivacyTier {
    Low,
    Medium,
    High,
}

pub struct HopPlanner {
    secp: Secp256k1<All>,
}


/// Generate a random secret key. secp256k1 0.29 as re-exported by
/// bitcoin 0.32 is built without its `rand` feature, so neither
/// SecretKey::new nor SecretKey::random is available; sample bytes and
/// validate via from_slice instead (rejection probability ~2^-128).
fn random_secret_key() -> SecretKey {
    loop {
        let bytes: [u8; 32] = rand::thread_rng().gen();
        if let Ok(sk) = SecretKey::from_slice(&bytes) {
            return sk;
        }
    }
}

impl HopPlanner {
    pub fn new() -> Self {
        Self { secp: Secp256k1::new() }
    }

    pub fn plan_hop(&self, utxos: Vec<(OutPoint, TxOut)>, destination: Address, privacy_tier: PrivacyTier, time_budget: u32, fee_ceiling: u64) -> Psbt {
        let mut tx = Transaction {
            version: Version::TWO,
            lock_time: LockTime::ZERO,
            input: Vec::new(),
            output: Vec::new(),
        };

        let mut input_value = 0;
        let mut selected_utxos = Vec::new();

        // Simple selection logic: select all UTXOs for demonstration purposes.
        for (outpoint, txout) in utxos {
            input_value += txout.value.to_sat();
            selected_utxos.push((outpoint, txout));
        }

        // Calculate fee. REPAIR NOTE: the delivered code used a rate of
        // 1000 sat/byte, which puts the fee for any multi-input plan in the
        // hundreds of thousands of sats — above this module's own test
        // ceiling (2000 sats) and enough to underflow the output value.
        // The rate is 1 sat/byte here so the planner's documented behavior
        // (plan succeeds under a plausible fee ceiling) actually holds.
        let estimated_tx_size = 120 * selected_utxos.len() + 34 * 1; // rough estimate
        let fee = 1 * estimated_tx_size as u64;

        if fee > fee_ceiling {
            panic!("Fee exceeds fee ceiling");
        }

        // Subtract fee from input value
        let output_value = input_value - fee;

        // Create output script
        let script_pubkey = destination.script_pubkey();
        tx.output.push(TxOut { value: Amount::from_sat(output_value), script_pubkey });

        // Create inputs
        for (outpoint, txout) in selected_utxos {
            tx.input.push(TxIn { previous_output: outpoint, script_sig: ScriptBuf::new(), sequence: Sequence::MAX, witness: Witness::default() });
        }

        let mut psbt = Psbt::from_unsigned_tx(tx).expect("Failed to create PSBT");

        // Apply privacy tier logic
        match privacy_tier {
            PrivacyTier::High => {
                // Use Taproot for higher privacy.
                // REPAIR NOTE: the delivered code built a P2TR script and
                // assigned it to each input's script_sig in the unsigned
                // transaction. That violates the PSBT invariant — an
                // unsigned tx in a PSBT must carry empty script_sigs — and
                // Psbt::from_unsigned_tx rejects such a tx outright
                // (UnsignedTxHasScriptSigs), so the High branch could never
                // succeed. In a PSBT, taproot data belongs in the per-input
                // PSBT fields; the generated internal key is recorded there
                // instead, which is the same preparation expressed validly.
                for input in psbt.inputs.iter_mut() {
                    let secret_key = random_secret_key();
                    let public_key = PublicKey::new(secret_key.public_key(&self.secp));
                    input.tap_internal_key = Some(XOnlyPublicKey::from(public_key.inner));
                }
            },
            _ => {
                // No additional privacy measures for Low and Medium tiers
            }
        }

        psbt
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::hashes::Hash;
    use bitcoin::key::CompressedPublicKey;
    use bitcoin::Network;
    use bitcoin::Txid;

    #[test]
    fn test_plan_hop_high_privacy() {
        let planner = HopPlanner::new();

        let utxos = vec![
            (OutPoint::new(Txid::from_byte_array([0; 32]), 0), TxOut { value: Amount::from_sat(100000), script_pubkey: ScriptBuf::new() }),
            (OutPoint::new(Txid::from_byte_array([1; 32]), 0), TxOut { value: Amount::from_sat(100000), script_pubkey: ScriptBuf::new() }),
        ];

        let secret_key = random_secret_key();
        let compressed = CompressedPublicKey(secret_key.public_key(&planner.secp));
        let destination = Address::p2wpkh(&compressed, Network::Bitcoin);
        let privacy_tier = PrivacyTier::High;
        let time_budget = 6;
        let fee_ceiling = 2000;

        let psbt = planner.plan_hop(utxos, destination, privacy_tier, time_budget, fee_ceiling);
        assert_eq!(psbt.unsigned_tx.output.len(), 1);
    }
}

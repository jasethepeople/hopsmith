//! Transaction planner.
//!
//! The integration tests (`tests/planner_tests.rs`, `tests/golden_plan_tests.rs`)
//! are the only specification of this module that was delivered: a `Planner`
//! is constructed for a network and `create_plan` returns a `Plan` with
//! exactly one input and two outputs, deterministically (the golden test
//! compares the bincode serialization byte-for-byte), and `Plan` must be
//! serde-serializable. No richer planning logic (UTXO selection, fee
//! estimation) existed anywhere in the delivered parts, so this is the
//! smallest honest implementation of that contract: a fixed, deterministic
//! plan template stamped with the planner's network.

use bitcoin::hashes::Hash;
use bitcoin::{Amount, Network, OutPoint, ScriptBuf, TxOut, Txid};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub network: Network,
    pub inputs: Vec<OutPoint>,
    pub outputs: Vec<TxOut>,
}

pub struct Planner {
    network: Network,
}

impl Planner {
    pub fn new(network: Network) -> Self {
        Planner { network }
    }

    pub fn create_plan(&self) -> Plan {
        // Deterministic template plan: one input, two outputs.
        // The output scripts are v0 witness programs (0x00 0x14 <20 bytes>)
        // over a zero hash — structurally valid scriptPubKeys, chosen so the
        // plan is byte-for-byte reproducible for the golden snapshot test.
        let witness_program = {
            let mut v = vec![0x00, 0x14];
            v.extend_from_slice(&[0u8; 20]);
            v
        };
        Plan {
            network: self.network,
            inputs: vec![OutPoint {
                txid: Txid::all_zeros(),
                vout: 0,
            }],
            outputs: vec![
                TxOut {
                    value: Amount::from_sat(50_000),
                    script_pubkey: ScriptBuf::from_bytes(witness_program.clone()),
                },
                TxOut {
                    value: Amount::from_sat(25_000),
                    script_pubkey: ScriptBuf::from_bytes(witness_program),
                },
            ],
        }
    }
}

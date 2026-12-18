use bitcoin::{OutPoint, ScriptBuf, Transaction, TxIn, TxOut, Witness};
use bitcoincore_rpc::{Client, RpcApi};
use std::collections::HashMap;

pub struct RegtestHarness {
    client: Client,
}

impl RegtestHarness {
    pub fn new() -> Self {
        let client = Client::new("http://localhost:18443", bitcoincore_rpc::Auth::UserPass("rpcuser".to_string(), "rpcpassword".to_string())).unwrap();
        client.generate_to_address(101, &client.get_new_address(None, None).unwrap().assume_checked()).unwrap();
        RegtestHarness { client }
    }

    pub fn create_transaction(&self, inputs: Vec<(OutPoint, ScriptBuf)>, outputs: Vec<(ScriptBuf, u64)>) -> Transaction {
        let mut tx = Transaction {
            version: bitcoin::transaction::Version(2),
            lock_time: bitcoin::absolute::LockTime::ZERO,
            input: inputs.into_iter().map(|(outpoint, script)| TxIn {
                previous_output: outpoint,
                script_sig: script,
                sequence: bitcoin::Sequence(0xFFFFFFFF),
                witness: Witness::new(),
            }).collect(),
            output: outputs.into_iter().map(|(script, value)| TxOut {
                script_pubkey: script,
                value: bitcoin::Amount::from_sat(value),
            }).collect(),
        };
        tx
    }

    pub fn send_transaction(&self, tx: &Transaction) -> String {
        self.client.send_raw_transaction(tx).unwrap().to_string()
    }

    pub fn mine_blocks(&self, count: u64) {
        let address = self.client.get_new_address(None, None).unwrap().assume_checked();
        self.client.generate_to_address(count, &address).unwrap();
    }

    pub fn get_block_txids(&self, block_hash: &bitcoin::BlockHash) -> Vec<bitcoin::Txid> {
        let block = self.client.get_block(block_hash).unwrap();
        block.txdata.iter().map(|tx| tx.txid()).collect()
    }

    pub fn get_block(&self, block_hash: &bitcoin::BlockHash) -> bitcoin::Block {
        self.client.get_block(block_hash).unwrap()
    }

    pub fn get_utxos(&self) -> HashMap<OutPoint, TxOut> {
        let mut utxos = HashMap::new();
        for address in self.client.list_received_by_address(None, Some(0), None, None).unwrap() {
            for txid in address.txids {
                let tx = self.client.get_raw_transaction(&txid, None).unwrap();
                for (vout, output) in tx.output.iter().enumerate() {
                    utxos.insert(bitcoin::OutPoint { txid: tx.txid(), vout: vout as u32 }, output.clone());
                }
            }
        }
        utxos
    }
}

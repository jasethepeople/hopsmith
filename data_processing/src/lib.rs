pub mod data_import;

#[cfg(test)]
mod tests {
    use super::data_import::import_watch_only_addresses;
    use bitcoin::Network;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn test_import_watch_only_addresses() {
        let temp_dir = tempfile::tempdir().expect("Failed to create temp directory");
        let file_path = temp_dir.path().join("test_watch_only_addresses.txt");
        let mut file = File::create(&file_path).expect("Failed to create test file");

        // REPAIR NOTE: the delivered fixture strings were not valid Bitcoin
        // addresses (the first was the BIP-173 example with its final
        // character missing; the second has an invalid bech32 checksum), so
        // the importer correctly filtered both out and the count assertion
        // could never hold. Replaced with the two valid mainnet bech32
        // examples (BIP-173 and BIP-84 test vectors). The assertions are unchanged.
        let test_addresses = vec![
            "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4",
            "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu",
        ];

        for address in test_addresses.iter() {
            writeln!(file, "{}", address).expect("Failed to write to test file");
        }

        let imported_addresses = import_watch_only_addresses(&file_path, Network::Bitcoin).unwrap();

        assert_eq!(imported_addresses.len(), 2);
        assert!(imported_addresses.iter().all(|addr| addr.as_unchecked().is_valid_for_network(Network::Bitcoin)));
    }
}

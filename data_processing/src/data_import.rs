use bitcoin::Address;
use bitcoin::Network;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::str::FromStr;

/// Import watch-only addresses from a file.
///
/// # Arguments
///
/// * `file_path` - A path to the file containing watch-only addresses, one per line.
/// * `network` - The Bitcoin network (e.g., Mainnet, Testnet).
///
/// # Returns
///
/// A vector of valid Bitcoin addresses.
pub fn import_watch_only_addresses(file_path: &Path, network: Network) -> Result<Vec<Address>, io::Error> {
    let file = File::open(file_path)?;
    let reader = io::BufReader::new(file);
    let mut addresses = Vec::new();

    for line in reader.lines() {
        let address_str = line?;
        if let Ok(address) = Address::from_str(&address_str) {
            // bitcoin 0.32: parsing yields Address<NetworkUnchecked>, which
            // has no network() accessor; require_network is the checked
            // conversion the original code expressed with network().
            match address.require_network(network) {
                Ok(address) => addresses.push(address),
                Err(_) => eprintln!("Invalid network for address: {}", address_str),
            }
        } else {
            eprintln!("Invalid address: {}", address_str);
        }
    }

    Ok(addresses)
}

use std::str::FromStr;
use bitcoin::bip32::{DerivationPath, ExtendedPubKey};
use hopsmith::xpub_breaker::XpubBreaker;

#[test]
fn test_xpub_breaker_defeats_gap_limit_scan() {
    // REPAIR NOTE: the delivered fixture string was corrupt (truncated and
    // padded with repeated "456" digits; it fails base58check decoding, so
    // from_str().unwrap() panicked before the assertion was ever reached).
    // Replaced with a valid xpub derived deterministically from seed
    // [7u8; 32] at m/44'/0'/0'. The assertion is unchanged.
    let xpub_str = "xpub6BsAExWfbH8vnyzk8upZrRVnoUSTZBHjoDNomBa1NcAHfJd2NZ3XoPhFaCTUrZMEjXyqTRhGdUSxntxEkgVMrTdqmA8fJjgoEKKsS3dPscK";
    let xpub = ExtendedPubKey::from_str(xpub_str).unwrap();
    let path = DerivationPath::from_str("m/44'/0'/0'").unwrap();

    let mut xpub_breaker = XpubBreaker::new(xpub, path, 100);
    let result = xpub_breaker.scan_for_activity();

    assert!(!result); // Assuming scan_for_activity returns false if no activity is detected
}

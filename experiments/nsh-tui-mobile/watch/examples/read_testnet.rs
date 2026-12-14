use std::{env, path::Path};
use fresnica_nsh_watch::read_testnet;

fn main() {
    let address = env::args().nth(1).expect("public Testnet G address required");
    let home = tempfile::tempdir().expect("temporary test directory");
    let snapshot = read_testnet(Path::new(home.path()), &address).expect("Testnet balance request failed");
    assert_eq!(snapshot.address, address);
    println!("testnet_read_ok=true address={} assets={} native_present={} temporary_wallets={}", snapshot.address, snapshot.assets.len(), snapshot.native.is_some(), home.path().read_dir().unwrap().count());
}

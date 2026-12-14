//! Read-only projection of the existing Fresnica Application Capability.
use fresnica_client::{BalanceAsset, FresnicaClient, NetworkProfile, import_watch_record};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub id: String,
    pub label: String,
    pub amount: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub address: String,
    pub native: Option<String>,
    pub assets: Vec<Asset>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadError {
    InvalidAddress,
    Unavailable,
}

pub fn read_testnet(app_data: &Path, address: &str) -> Result<Snapshot, ReadError> {
    let profile = NetworkProfile::for_network("testnet").map_err(|_| ReadError::Unavailable)?;
    read(app_data, address, profile)
}

// No caller-supplied network endpoint in the app. The private profile parameter
// lets the test exercise the real client against an isolated HTTP fixture.
fn read(app_data: &Path, address: &str, profile: NetworkProfile) -> Result<Snapshot, ReadError> {
    let watch = import_watch_record("nsh-watch", "testnet", address.trim())
        .map_err(|_| ReadError::InvalidAddress)?;
    std::fs::create_dir_all(app_data).map_err(|_| ReadError::Unavailable)?;
    let home = tempfile::tempdir_in(app_data).map_err(|_| ReadError::Unavailable)?;
    let client =
        FresnicaClient::from_profile(home.path(), profile).map_err(|_| ReadError::Unavailable)?;
    client
        .storage()
        .save(&watch, false)
        .map_err(|_| ReadError::Unavailable)?;
    let result = client
        .balances(Some("nsh-watch"))
        .map_err(|_| ReadError::Unavailable)?;
    let native = result
        .balances
        .iter()
        .find(|row| row.asset == BalanceAsset::Native)
        .map(|row| row.balance.clone());
    let assets = result
        .balances
        .into_iter()
        .map(|row| Asset {
            id: row.asset.identity(),
            label: match row.asset {
                BalanceAsset::Native => "XLM".into(),
                BalanceAsset::Issued { code, .. } => code,
                BalanceAsset::LiquidityPoolShare { .. } => "Pool share".into(),
            },
            amount: row.balance,
        })
        .collect();
    Ok(Snapshot {
        address: watch.address,
        native,
        assets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::time::{Duration, Instant};

    const ACCOUNT: &str = "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF";
    const ISSUER: &str = "GDLVVGABQKYQVN6VJP7NHSLEA45A5YLS6PNKMIZFV4BBU2HXA5IRVHUR";

    fn fixture(status: u16, body: String) -> (NetworkProfile, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(8);
            let mut socket = loop {
                match listener.accept() {
                    Ok((socket, _)) => break socket,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(10))
                    }
                    Err(e) => panic!("fixture did not receive request: {e}"),
                }
            };
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut reader = BufReader::new(&mut socket);
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            assert_eq!(first.trim(), format!("GET /accounts/{ACCOUNT} HTTP/1.1"));
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
            }
            write!(socket, "HTTP/1.1 {status} Fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).unwrap();
        });
        (
            NetworkProfile::for_network("testnet")
                .unwrap()
                .with_horizon_url(&endpoint)
                .unwrap(),
            server,
        )
    }

    #[test]
    fn real_client_reads_exact_asset_identity_and_removes_temporary_watch_storage() {
        let dir = tempfile::tempdir().unwrap();
        let body = format!(
            r#"{{"account_id":"{ACCOUNT}","balances":[{{"asset_type":"native","balance":"12.5000000"}},{{"asset_type":"credit_alphanum4","asset_code":"USD","asset_issuer":"{ISSUER}","balance":"7.0000001"}}]}}"#
        );
        let (profile, server) = fixture(200, body);
        let result = read(dir.path(), ACCOUNT, profile).unwrap();
        server.join().unwrap();
        assert_eq!(result.address, ACCOUNT);
        assert_eq!(result.native.as_deref(), Some("12.5"));
        assert_eq!(result.assets[1].id, format!("USD:{ISSUER}"));
        assert_eq!(result.assets[1].amount, "7.0000001");
        assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    }

    #[test]
    fn invalid_address_is_rejected_without_storage_or_network() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            read_testnet(dir.path(), "invalid"),
            Err(ReadError::InvalidAddress)
        );
        assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    }

    #[test]
    fn missing_account_is_not_reported_as_zero_balance() {
        let dir = tempfile::tempdir().unwrap();
        let (profile, server) = fixture(404, "{}".into());
        assert_eq!(
            read(dir.path(), ACCOUNT, profile),
            Err(ReadError::Unavailable)
        );
        server.join().unwrap();
        assert_eq!(dir.path().read_dir().unwrap().count(), 0);
    }
}

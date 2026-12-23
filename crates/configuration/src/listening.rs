//! The two keys `ceyx probe` reads (REL-4.2): where the server listens, whatever the rest of the
//! file holds.

use std::net::{IpAddr, SocketAddr};
use std::path::Path;

use crate::check::check_value;
use crate::kind::{KeyDefault, Value};
use crate::registry::Registry;

/// The table of the two keys.
const SERVER: &str = "server";

/// Where the server of the configuration file at `path` listens: `server.listen_address` and
/// `server.listen_port`, each checked against `registry` and with its default when the file leaves
/// it out. No other key is looked at, so a wrong value in one changes nothing (REL-4.2).
///
/// `None` when the file cannot be read, is not TOML, has no table `server` or gives one of the two
/// keys a value it does not accept.
///
/// ```
/// use ceyx_configuration::{Registry, read_listening_address};
///
/// let path = std::env::temp_dir().join(format!("ceyx-example-{}.toml", std::process::id()));
/// std::fs::write(&path, "[server]\nlisten_port = 9443\n[session]\nidle = 'never'\n")?;
/// let address = read_listening_address(&path, &Registry::installation_0_4_0());
/// std::fs::remove_file(&path)?;
/// assert_eq!(address, "127.0.0.1:9443".parse().ok());
/// # Ok::<(), std::io::Error>(())
/// ```
#[must_use]
pub fn read_listening_address(path: &Path, registry: &Registry) -> Option<SocketAddr> {
    let text = std::fs::read_to_string(path).ok()?;
    let file: toml::Table = text.parse().ok()?;
    let server = file.get(SERVER)?.as_table()?;
    let value = |name| {
        let spec = registry.key(SERVER, name)?;
        match (server.get(name), &spec.default) {
            (Some(written), _) => check_value(written, &spec.kind, &spec.path.pointer()).ok(),
            (None, KeyDefault::Constant(default)) => Some(default.clone()),
            (None, _) => None,
        }
    };
    let (Value::Text(address), Value::Integer(port)) =
        (value("listen_address")?, value("listen_port")?)
    else {
        return None;
    };
    let address: IpAddr = address.parse().ok()?;
    Some(SocketAddr::new(address, u16::try_from(port).ok()?))
}

//! What a night is run with: its arguments, and the store the environment names (CFG-5, STO-4.7).

use std::net::SocketAddr;
use std::time::Duration;

/// The variable of the endpoint of the store.
const ENDPOINT: &str = "CEYX_LOAD_ENDPOINT";

/// The variable of the bucket of the store.
const BUCKET: &str = "CEYX_LOAD_BUCKET";

/// The variables of the keys, which the storage client itself reads (CFG-5.5): only checked to be
/// set, never held or printed.
const KEYS: [&str; 2] = ["AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY"];

/// How long a night lasts (PRF-9.1).
const NIGHT: Duration = Duration::from_hours(1);

/// How the program is used.
pub(crate) const USAGE: &str = "usage: chaos [--seed <number>] [--minutes <number>]";

/// What a night is run with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    /// The endpoint: the address of the store, over plain HTTP.
    endpoint: String,
    /// The bucket.
    bucket: String,
    /// The seed, when the arguments give one: that of a night to repeat.
    pub(crate) seed: Option<u64>,
    /// How long the night lasts.
    pub(crate) lasts: Duration,
}

impl Settings {
    /// The settings of `arguments` and of the environment read through `variable`.
    ///
    /// # Errors
    ///
    /// What is missing or wrong.
    pub(crate) fn read(
        arguments: &[String],
        variable: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Self, String> {
        let mut settings = Self {
            endpoint: String::new(),
            bucket: String::new(),
            seed: None,
            lasts: NIGHT,
        };
        for pair in arguments.chunks(2) {
            let [name, value] = pair else {
                return Err(USAGE.to_owned());
            };
            let value: u64 = value.parse().map_err(|_| USAGE.to_owned())?;
            match name.as_str() {
                "--seed" => settings.seed = Some(value),
                "--minutes" => settings.lasts = Duration::from_secs(value.saturating_mul(60)),
                _ => return Err(USAGE.to_owned()),
            }
        }
        let needed = |name: &str| variable(name).ok_or_else(|| format!("{name} is not set"));
        settings.endpoint = needed(ENDPOINT)?;
        settings.bucket = needed(BUCKET)?;
        for key in KEYS {
            needed(key)?;
        }
        Ok(settings)
    }

    /// The address of the store, or `None` when the endpoint is not `http://<address>:<port>`:
    /// the ways to the store pass plain HTTP on.
    pub(crate) fn address(&self) -> Option<SocketAddr> {
        self.endpoint.strip_prefix("http://")?.parse().ok()
    }

    /// The table `storage` of a server that reaches the store at `endpoint`, under `prefix`.
    pub(crate) fn storage(&self, endpoint: &str, prefix: &str) -> String {
        format!(
            "[storage]\nendpoint = '{endpoint}'\nbucket = '{}'\nprefix = '{prefix}'\n\
             addressing = \"path\"\n",
            self.bucket
        )
    }
}

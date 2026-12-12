//! The settings of the measurement, read from the environment of the workflow, and the
//! configuration of a server built from them (CFG-5, STO-4.7).

/// The variable of the endpoint of the store.
const ENDPOINT: &str = "CEYX_LOAD_ENDPOINT";

/// The variable of the bucket of the store.
const BUCKET: &str = "CEYX_LOAD_BUCKET";

/// The variables of the source `environment` of CFG-5.5, read by the storage client itself.
/// They are only checked to be set here: their values are never held, printed or written.
const KEYS: [&str; 2] = ["AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY"];

/// The exit code of a variable that is not set.
pub(crate) const MISSING_EXIT_CODE: u8 = 2;

/// Where the store of the measurement is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    /// The endpoint, `CEYX_LOAD_ENDPOINT`.
    endpoint: String,
    /// The bucket, `CEYX_LOAD_BUCKET`.
    bucket: String,
}

/// A variable of the environment that is not set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MissingVariable(&'static str);

impl MissingVariable {
    /// The line printed for it.
    pub(crate) fn line(self) -> String {
        format!("storage-load: {} is not set", self.0)
    }
}

/// The settings read through `variable`: the endpoint and the bucket, and the two keys checked
/// to be set, in that order.
///
/// # Errors
///
/// The first variable that is not set.
pub(crate) fn settings(
    variable: &dyn Fn(&str) -> Option<String>,
) -> Result<Settings, MissingVariable> {
    let endpoint = variable(ENDPOINT).ok_or(MissingVariable(ENDPOINT))?;
    let bucket = variable(BUCKET).ok_or(MissingVariable(BUCKET))?;
    for key in KEYS {
        if variable(key).is_none() {
            return Err(MissingVariable(key));
        }
    }
    Ok(Settings { endpoint, bucket })
}

impl Settings {
    /// The configuration of a server of the run under `prefix` (CFG-5.2 to CFG-5.5): the
    /// endpoint, the bucket, the prefix, path-style addressing, the default region and the
    /// default source of credentials, `environment`.
    pub(crate) fn configuration_text(&self, prefix: &str) -> String {
        format!(
            "[storage]\nendpoint = {}\nbucket = {}\nprefix = {}\naddressing = \"path\"\n",
            quoted(&self.endpoint),
            quoted(&self.bucket),
            quoted(prefix),
        )
    }
}

/// `text` as a TOML literal string. A text that holds an apostrophe or a line break makes the
/// configuration invalid, which reading it then reports.
fn quoted(text: &str) -> String {
    format!("'{text}'")
}

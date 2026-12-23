//! The findings of reading a configuration and the refusal that holds them (CFG-1.2,
//! ADM-1.5, ADM-2.1, ADM-2.5).

use ceyx_contracts::error::{ErrorCode, RetryAfterErrorCode};

use crate::brand::BrandRefusal;
use crate::key::KeyPath;

/// The code of a finding of the configuration: one of the two codes of ADM-2.1, or the
/// refusal of the brand color of ADM-2.5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ConfigurationCode {
    /// `CYX_ADM_CONFIG_INVALID`: the file, a key or a value is not valid.
    ConfigInvalid,
    /// `CYX_ADM_SECRET_UNREADABLE`: a secret's file or variable cannot be read.
    SecretUnreadable,
    /// `CYX_DSG_BRAND_REFUSED`: the brand color fails a test of DSG-2.5 (ADM-2.5).
    BrandRefused,
}

impl ConfigurationCode {
    /// The code of the registry, `CYX_…`.
    ///
    /// ```
    /// use ceyx_configuration::ConfigurationCode;
    ///
    /// assert_eq!(ConfigurationCode::ConfigInvalid.as_str(), "CYX_ADM_CONFIG_INVALID");
    /// ```
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConfigInvalid => ErrorCode::ADM_CONFIG_INVALID.as_str(),
            Self::SecretUnreadable => RetryAfterErrorCode::ADM_SECRET_UNREADABLE.as_str(),
            Self::BrandRefused => ErrorCode::DSG_BRAND_REFUSED.as_str(),
        }
    }

    /// The fixed English message of the code (ERR-1.8).
    ///
    /// ```
    /// use ceyx_configuration::ConfigurationCode;
    /// use ceyx_contracts::error::ErrorCode;
    ///
    /// let code = ConfigurationCode::BrandRefused;
    /// assert_eq!(code.message(), ErrorCode::DSG_BRAND_REFUSED.message());
    /// ```
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::ConfigInvalid => ErrorCode::ADM_CONFIG_INVALID.message(),
            Self::SecretUnreadable => RetryAfterErrorCode::ADM_SECRET_UNREADABLE.message(),
            Self::BrandRefused => ErrorCode::DSG_BRAND_REFUSED.message(),
        }
    }
}

/// One problem of a configuration: its code, its place, what is accepted there and, for a
/// brand color refused, the test that failed. A finding never holds the value that was
/// written (CFG-1.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The code.
    code: ConfigurationCode,
    /// The JSON Pointer of the place, `""` for the whole file.
    place: String,
    /// The texts accepted at the place; empty when none is given.
    accepted: Vec<String>,
    /// The name of the test of DSG-2.5 that failed; only for `CYX_DSG_BRAND_REFUSED`.
    test: Option<String>,
}

impl Finding {
    /// A finding `CYX_ADM_CONFIG_INVALID` at the key `key`, accepting `accepted`. Used by a
    /// cross rule; `accepted` never holds a value that was written.
    ///
    /// ```
    /// use ceyx_configuration::{Finding, KeyPath};
    ///
    /// let key = KeyPath::parse("storage.folder").unwrap();
    /// let finding = Finding::invalid(&key, vec!["a path".to_owned()]);
    /// assert_eq!((finding.place(), finding.accepted()), ("/storage/folder", &["a path".to_owned()][..]));
    /// ```
    #[must_use]
    pub fn invalid(key: &KeyPath, accepted: Vec<String>) -> Self {
        Self::new(ConfigurationCode::ConfigInvalid, key.pointer(), accepted)
    }

    /// The finding of `code` at `place`, accepting `accepted`.
    pub(crate) const fn new(code: ConfigurationCode, place: String, accepted: Vec<String>) -> Self {
        Self {
            code,
            place,
            accepted,
            test: None,
        }
    }

    /// The finding `CYX_DSG_BRAND_REFUSED` at `place` of the brand color refused by `refusal`
    /// (ADM-2.5): it names the first test that failed, and accepts the nearest color that
    /// passes, or nothing when there is none.
    pub(crate) fn brand_refused(place: String, refusal: BrandRefusal) -> Self {
        Self {
            code: ConfigurationCode::BrandRefused,
            place,
            accepted: refusal
                .nearest()
                .map(|nearest| nearest.to_string())
                .into_iter()
                .collect(),
            test: Some(refusal.test().to_string()),
        }
    }

    /// The code.
    ///
    /// ```
    /// use ceyx_configuration::{ConfigurationCode, Registry, read};
    ///
    /// let refusal = read("no table", &Registry::installation()).unwrap_err();
    /// assert_eq!(refusal.findings()[0].code(), ConfigurationCode::ConfigInvalid);
    /// ```
    #[must_use]
    pub const fn code(&self) -> ConfigurationCode {
        self.code
    }

    /// The JSON Pointer of the place, `""` for the whole file.
    ///
    /// ```
    /// use ceyx_configuration::{Registry, read};
    ///
    /// let refusal = read("[storage]\nbucket = 7\n", &Registry::installation()).unwrap_err();
    /// assert_eq!(refusal.findings()[0].place(), "/storage/bucket");
    /// ```
    #[must_use]
    pub fn place(&self) -> &str {
        &self.place
    }

    /// The texts accepted at the place; empty when none is given.
    ///
    /// ```
    /// use ceyx_configuration::{Registry, read};
    ///
    /// let file = "[storage]\nsnapshot_records = 1\n";
    /// let refusal = read(file, &Registry::installation()).unwrap_err();
    /// assert_eq!(refusal.findings()[0].accepted(), ["500", "100000"]);
    /// ```
    #[must_use]
    pub fn accepted(&self) -> &[String] {
        &self.accepted
    }

    /// The name of the test of DSG-2.5 that failed, written as DSG-2.5 writes it; `None` for
    /// every finding but `CYX_DSG_BRAND_REFUSED`.
    ///
    /// ```
    /// use ceyx_configuration::{ConfigurationCode, Registry, read};
    ///
    /// let file = "[brand]\ncolor = '#808080'\n";
    /// let refusal = read(file, &Registry::installation_0_2_0()).unwrap_err();
    /// let findings = refusal.findings();
    /// let brand = findings.iter().find(|one| one.code() == ConfigurationCode::BrandRefused).unwrap();
    /// assert_eq!(brand.test(), Some("chroma"));
    /// ```
    #[must_use]
    pub fn test(&self) -> Option<&str> {
        self.test.as_deref()
    }
}

/// A configuration refused: its findings, never empty, sorted by place text then code text
/// in byte order, each place once per code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigurationRefusal {
    /// The findings, sorted.
    findings: Vec<Finding>,
}

impl ConfigurationRefusal {
    /// The refusal of `findings`, or `None` when there is none.
    pub(crate) fn from_findings(mut findings: Vec<Finding>) -> Option<Self> {
        findings.sort_by(|first, second| {
            (first.place.as_str(), first.code.as_str())
                .cmp(&(second.place.as_str(), second.code.as_str()))
        });
        findings
            .dedup_by(|later, earlier| later.place == earlier.place && later.code == earlier.code);
        (!findings.is_empty()).then_some(Self { findings })
    }

    /// The refusal of one finding.
    pub(crate) fn single(finding: Finding) -> Self {
        Self {
            findings: vec![finding],
        }
    }

    /// The findings, never empty, sorted by place then code.
    ///
    /// ```
    /// use ceyx_configuration::{Registry, read};
    ///
    /// let file = "[unknown]\n[storage]\nbucket = 7\n";
    /// let refusal = read(file, &Registry::installation()).unwrap_err();
    /// let places: Vec<&str> = refusal.findings().iter().map(|finding| finding.place()).collect();
    /// assert_eq!(places, ["/storage/bucket", "/unknown"]);
    /// ```
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }
}

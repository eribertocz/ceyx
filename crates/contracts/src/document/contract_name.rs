//! The closed list of contract names (CON-1.21) and contract versions (CON-1.1).

/// Declares the contract names, in the order of the table "Contracts Ceyx owns".
macro_rules! contract_names {
    ($($variant:ident => $name:literal,)*) => {
        /// A contract Ceyx owns: the closed list of the table "Contracts Ceyx owns"
        /// (CON-1.21).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum ContractName {
            $(
                #[doc = concat!("`", $name, "`.")]
                $variant,
            )*
        }

        impl ContractName {
            /// Every contract, in the order of the table.
            pub const ALL: [Self; 56] = [$(Self::$variant,)*];

            /// The exact name of the contract, such as `ceyx.dashboard`.
            ///
            /// ```
            /// use ceyx_contracts::document::ContractName;
            ///
            /// assert_eq!(ContractName::Dashboard.as_str(), "ceyx.dashboard");
            /// ```
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }
        }
    };
}

contract_names! {
    Dashboard => "ceyx.dashboard",
    Panel => "ceyx.panel",
    Intent => "ceyx.intent",
    Edit => "ceyx.edit",
    CheckReport => "ceyx.check_report",
    ChangeSummary => "ceyx.change_summary",
    ViewState => "ceyx.view_state",
    Opening => "ceyx.opening",
    PanelRequest => "ceyx.panel_request",
    PanelResult => "ceyx.panel_result",
    ExportRequest => "ceyx.export_request",
    Capabilities => "ceyx.capabilities",
    Error => "ceyx.error",
    Event => "ceyx.event",
    Installation => "ceyx.installation",
    SignOut => "ceyx.sign_out",
    ActivityRecord => "ceyx.activity_record",
    Entry => "ceyx.entry",
    Folder => "ceyx.folder",
    LibraryRequest => "ceyx.library_request",
    AccessPreview => "ceyx.access_preview",
    Page => "ceyx.page",
    EntryVersion => "ceyx.entry_version",
    PublicLink => "ceyx.public_link",
    Person => "ceyx.person",
    Sessions => "ceyx.sessions",
    PersonChange => "ceyx.person_change",
    AdminPerson => "ceyx.admin_person",
    AdminPersonalFolder => "ceyx.admin_personal_folder",
    Health => "ceyx.health",
    ActivityVerification => "ceyx.activity_verification",
    Step => "ceyx.step",
    FeedRecords => "ceyx.feed_records",
    ServerRegistration => "ceyx.server_registration",
    ActivityGroup => "ceyx.activity_group",
    Resources => "ceyx.resources",
    Layout => "ceyx.layout",
    EntryState => "ceyx.entry_state",
    FolderTree => "ceyx.folder_tree",
    FolderTreePart => "ceyx.folder_tree_part",
    Grants => "ceyx.grants",
    NameClaim => "ceyx.name_claim",
    WorkStep => "ceyx.work_step",
    Snapshot => "ceyx.snapshot",
    SnapshotPart => "ceyx.snapshot_part",
    Condemned => "ceyx.condemned",
    ActivityJoined => "ceyx.activity_joined",
    ActivityDay => "ceyx.activity_day",
    Bundles => "ceyx.bundles",
    BundleFiles => "ceyx.bundle_files",
    End => "ceyx.end",
    UiManifest => "ceyx.ui_manifest",
    UiMessage => "ceyx.ui_message",
    DesignTokens => "ceyx.design_tokens",
    SearchEntry => "ceyx.search_entry",
    Reference => "ceyx.reference",
}

impl ContractName {
    /// The contract whose name is exactly `name`: no case folding, no trimming.
    ///
    /// ```
    /// use ceyx_contracts::document::ContractName;
    ///
    /// assert_eq!(ContractName::from_name("ceyx.folder"), Some(ContractName::Folder));
    /// assert_eq!(ContractName::from_name("ceyx.Folder"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|contract| contract.as_str() == name)
    }
}

/// A contract version `MAJOR.MINOR.PATCH`: each part `0` or a decimal without a leading zero
/// that fits in `u32`; no pre-release or build part.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ContractVersion(String);

impl ContractVersion {
    /// The version written `text`, or `None` when it does not have that form.
    ///
    /// ```
    /// use ceyx_contracts::document::ContractVersion;
    ///
    /// assert!(ContractVersion::parse("1.2.0").is_some());
    /// assert!(ContractVersion::parse("1.2").is_none());
    /// assert!(ContractVersion::parse("1.02.0").is_none());
    /// assert!(ContractVersion::parse("1.2.0-beta").is_none());
    /// ```
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let three = (0..3).all(|_| parts.next().is_some_and(is_version_part));
        (three && parts.next().is_none()).then(|| Self(text.to_owned()))
    }

    /// The text of the version, as it was parsed.
    ///
    /// ```
    /// use ceyx_contracts::document::ContractVersion;
    ///
    /// assert_eq!(ContractVersion::parse("1.2.0").unwrap().as_str(), "1.2.0");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether `part` is `0`, or a decimal without a leading zero that fits in `u32`.
fn is_version_part(part: &str) -> bool {
    let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let no_leading_zero = part == "0" || !part.starts_with('0');
    digits && no_leading_zero && part.parse::<u32>().is_ok()
}

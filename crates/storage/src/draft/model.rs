//! What a draft is named by, who saves an edit, and a draft as a server holds it (STO-6.1,
//! STO-6.5, CON-5.14, CON-5.22).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    DashboardDocument, EditDocument, EditPersonIdentity, EditStoredDoor,
};

use crate::sequence::{ContentName, SequenceName, Step};

/// Applying an edit, a pure function of a later module that storage receives (a port). Storage
/// calls it only to rebuild a draft (STO-6.2, STO-6.4); it never checks or interprets
/// operations.
pub trait ApplyEdit: Send + Sync {
    /// The version `edit` gives when applied to `version`.
    ///
    /// # Errors
    ///
    /// The failure of applying, which storage answers as given.
    fn apply(
        &self,
        version: &DashboardDocument,
        edit: &EditDocument,
    ) -> Result<DashboardDocument, Failure>;
}

/// A draft, named by its caller: the sequence of its steps and the content of its first version
/// (STO-6.1, CON-5.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// The sequence of the steps of the draft.
    pub sequence: SequenceName,
    /// The content of the first version of the draft.
    pub first_version: ContentName,
}

/// Who saves an edit, given by the caller for each save (CON-5.22).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Author {
    /// The person who sent the edit.
    pub person: EditPersonIdentity,
    /// The door the edit came through.
    pub door: EditStoredDoor,
    /// The client name of the token: present exactly when the door is not `browser`.
    pub client: Option<String>,
}

/// A draft as a server holds it: the last step read or written, or none, and the version it
/// gives (STO-6.2, STO-6.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldDraft {
    /// The last step of the draft this server knows, `None` before the first.
    last: Option<Step>,
    /// The version of the draft after `last`.
    version: DashboardDocument,
}

impl HeldDraft {
    /// The draft whose last step is `last` and whose version is `version`.
    pub(super) const fn new(last: Option<Step>, version: DashboardDocument) -> Self {
        Self { last, version }
    }

    /// The last step this server knows, `None` when the draft has no step.
    #[must_use]
    pub const fn last(&self) -> Option<&Step> {
        self.last.as_ref()
    }

    /// The version of the draft.
    #[must_use]
    pub const fn version(&self) -> &DashboardDocument {
        &self.version
    }

    /// The draft after `step`, the step a [`save_edit`](super::save_edit) on this draft
    /// answered as saved, and `version`, the version its caller applied (STO-6.5).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `step` is not the step after this draft's last step in the
    /// same sequence: a defect of the caller.
    pub fn after_save(self, step: Step, version: DashboardDocument) -> Result<Self, Failure> {
        let follows = match &self.last {
            None => step.number().get() == 1,
            Some(last) => {
                last.sequence() == step.sequence() && last.number().next() == Some(step.number())
            }
        };
        if !follows {
            return Err(Failure::internal());
        }
        Ok(Self::new(Some(step), version))
    }
}

/// The outcome of saving an edit (STO-3.3, STO-6.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveOutcome {
    /// The step this writer created: the edit is saved.
    Saved(Step),
    /// Another writer took the number: nothing else was written, and the caller reads the new
    /// steps and decides again (CON-5.6).
    Taken,
}

/// The step that holds a repeated key, and what applying its edit again needs (STO-6.4,
/// CON-5.15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyFound {
    /// The step whose stored edit has the key.
    pub step: Step,
    /// The version before that step.
    pub version_before: DashboardDocument,
    /// The edit of that step, as stored.
    pub edit: EditDocument,
}

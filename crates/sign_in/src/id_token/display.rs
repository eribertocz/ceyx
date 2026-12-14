//! The name and e-mail of a person, copied from the ID token for display only (SGN-3.7).

use ceyx_text::normalization::is_nfc;

use super::claims::{Claim, Claims};

/// The most characters of a name (CON-19.5).
const MOST_NAME_CHARACTERS: usize = 200;

/// The most characters of an e-mail (CON-19.5).
const MOST_EMAIL_CHARACTERS: usize = 320;

/// The claim `name` of `claims`, when it is a text of 1 to 200 characters in NFC (SGN-3.7).
pub(super) fn name_of(claims: &Claims) -> Option<String> {
    shown_text(claims, "name", MOST_NAME_CHARACTERS)
}

/// The claim `email` of `claims`, when it is a text of 1 to 320 characters in NFC (SGN-3.7).
pub(super) fn email_of(claims: &Claims) -> Option<String> {
    shown_text(claims, "email", MOST_EMAIL_CHARACTERS)
}

/// The claim `claim` of `claims`, when it is a text of 1 to `most` characters in NFC;
/// otherwise nothing, never a reason to refuse the sign-in (SGN-3.7, CON-19.5).
fn shown_text(claims: &Claims, claim: &str, most: usize) -> Option<String> {
    let Claim::Present(text) = claims.text(claim) else {
        return None;
    };
    let characters = text.chars().count();
    ((1..=most).contains(&characters) && is_nfc(text)).then(|| text.to_owned())
}

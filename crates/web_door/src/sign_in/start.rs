//! `GET /signin` (SGN-3, CON-45.1, CON-45.2): the place asked for, an arrival from another
//! site, and the start of an attempt.

use ceyx_contracts::error::Failure;
use ceyx_http_server::{InboundRequest, Reply, ReplyBody, Status};
use ceyx_sign_in::attempt::KeptPlace;
use ceyx_telemetry::Outcome;

use super::arrival::arrives_from_another_site;
use super::entries::{SignInEntry, entry_to_start};
use super::page::{failure_page, navigation_page};
use super::provider::unavailable_at_start;
use super::query::parameter;
use super::routes::SignInRoutes;

/// The address of the sign-in screen, with no code (REL-5.4).
const SIGN_IN_SCREEN: &str = "/#signin";

/// The query parameter of the place asked for (CON-45.1).
const PLACE_PARAMETER: &str = "place";

impl SignInRoutes<'_, '_> {
    /// The answer of `GET /signin`. An arrival from another site gets the page that navigates
    /// to the same path and query, and nothing is started or stored (CON-45.2). With several
    /// issuer entries, a request that does not name one of them gets the page that navigates to the
    /// sign-in screen, and nothing is started or stored (REL-5.4). Otherwise an
    /// attempt starts for the place asked for and the person is sent to the provider (302)
    /// with the attempt cookie (SGN-3.2). A failure answers the page of CON-43.4:
    /// `CYX_SIGN_PROVIDER_UNAVAILABLE` when the provider cannot be read (SGN-3.5),
    /// `CYX_SIGN_TOO_MANY_ATTEMPTS` over a limit (SGN-3.19), or the failure of storage.
    pub(super) async fn start(&self, request: &InboundRequest) -> Reply {
        if arrives_from_another_site(&request.head) {
            return navigation_page(&request.head.target);
        }
        let Some(entry) = entry_to_start(self.entries, &request.head.target) else {
            return navigation_page(SIGN_IN_SCREEN);
        };
        match self.started(entry, request).await {
            Ok(reply) => reply,
            Err(failure) => {
                self.refusals.signed_in(Outcome::Error(failure.class()));
                failure_page(failure, request.request_id)
            }
        }
    }

    /// The attempt at `entry` started for `request`, and the redirect to its provider.
    async fn started(
        &self,
        entry: &SignInEntry,
        request: &InboundRequest,
    ) -> Result<Reply, Failure> {
        let provider = entry
            .provider
            .current(&self.provider_source(entry))
            .await
            .map_err(|_| unavailable_at_start())?;
        let place = asked_place(&request.head.target);
        let started = self
            .attempts(entry, &provider)
            .start(request.client_address, place)
            .await?;
        Ok(Reply::new(
            Status::ToIdentityProvider(started.address),
            ReplyBody::Empty,
        )
        .with_cookie(started.cookie))
    }
}

/// The place kept for the request target `target` (SGN-3.3, CON-45.1): the query parameter
/// `place`, percent-decoded once, when it is a path inside Ceyx; `/` when it is absent, present
/// more than once, not decodable, or not such a path. No other parameter is read for it.
fn asked_place(target: &str) -> KeptPlace {
    parameter(target, PLACE_PARAMETER)
        .map_or_else(KeptPlace::start, |place| KeptPlace::asked(&place))
}

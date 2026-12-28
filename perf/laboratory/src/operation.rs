//! The functions of Accipiter's API the laboratory answers, by the identifiers of its published
//! description.

use hyper::Method;
use serde::{Deserialize, Serialize};

/// A function of the API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Operation {
    /// `POST /v1/query`.
    Query,
    /// `GET /v1/requests/{id}`.
    GetRequest,
    /// `DELETE /v1/requests/{id}`.
    CancelRequest,
    /// `GET /v1/receipts/{id}`.
    GetReceipt,
    /// `POST /v1/sessions`.
    OpenSession,
    /// `GET /v1/sessions/current`.
    DescribeSession,
    /// `DELETE /v1/sessions/current`.
    CloseSession,
    /// `GET /v1/sessions/current/news`.
    SessionNews,
    /// `POST /v1/sessions/current/renew`.
    RenewSession,
    /// `GET /v1/catalog`.
    GetCatalog,
    /// `POST /v1/values`.
    FieldValues,
    /// `GET /v1/freshness`.
    Freshness,
    /// `GET /v1/capabilities`.
    Capabilities,
    /// `GET /.well-known/accipiter-receipt-keys`.
    ReceiptKeys,
    /// `GET /healthz`.
    Healthz,
    /// `GET /readyz`.
    Readyz,
}

/// What a request asks for.
pub(crate) enum Asked {
    /// A function, and the identifier of its path when it has one.
    Function(Operation, Option<String>),
    /// A function Accipiter describes and brings in a later version.
    Later(&'static str),
    /// A path that has other methods.
    OtherMethod,
    /// Nothing of the API.
    Nothing,
}

impl Operation {
    /// Every function.
    pub(crate) const ALL: [Self; 16] = [
        Self::Query,
        Self::GetRequest,
        Self::CancelRequest,
        Self::GetReceipt,
        Self::OpenSession,
        Self::DescribeSession,
        Self::CloseSession,
        Self::SessionNews,
        Self::RenewSession,
        Self::GetCatalog,
        Self::FieldValues,
        Self::Freshness,
        Self::Capabilities,
        Self::ReceiptKeys,
        Self::Healthz,
        Self::Readyz,
    ];

    /// Whether it needs an access token.
    pub(crate) const fn needs_token(self) -> bool {
        !matches!(self, Self::ReceiptKeys | Self::Healthz | Self::Readyz)
    }

    /// Whether its answer has a body.
    pub(crate) const fn answers_a_body(self) -> bool {
        !matches!(self, Self::CloseSession | Self::Healthz | Self::Readyz)
    }

    /// Whether its answer is a document, to which a case may add members.
    pub(crate) const fn answers_a_document(self) -> bool {
        self.answers_a_body() && !matches!(self, Self::Query | Self::GetReceipt)
    }

    /// Whether it counts in the limits of a person: a query and the discover functions but the
    /// capabilities (Accipiter LIM-4.2, DIS-1.8).
    pub(crate) const fn is_limited(self) -> bool {
        matches!(
            self,
            Self::Query | Self::GetCatalog | Self::FieldValues | Self::Freshness
        )
    }

    /// The function that `method` asks at `path`.
    pub(crate) fn asked(method: &Method, path: &str) -> Asked {
        let segments: Vec<&str> = path.split('/').skip(1).collect();
        let (functions, identifier): (&[(Method, Self)], _) = match segments.as_slice() {
            ["v1", "query"] => (&[(Method::POST, Self::Query)], None),
            ["v1", "requests", id] => (
                &[
                    (Method::GET, Self::GetRequest),
                    (Method::DELETE, Self::CancelRequest),
                ],
                Some((*id).to_owned()),
            ),
            ["v1", "receipts", id] => (&[(Method::GET, Self::GetReceipt)], Some((*id).to_owned())),
            ["v1", "sessions"] => (&[(Method::POST, Self::OpenSession)], None),
            ["v1", "sessions", "current"] => (
                &[
                    (Method::GET, Self::DescribeSession),
                    (Method::DELETE, Self::CloseSession),
                ],
                None,
            ),
            ["v1", "sessions", "current", "news"] => (&[(Method::GET, Self::SessionNews)], None),
            ["v1", "sessions", "current", "renew"] => (&[(Method::POST, Self::RenewSession)], None),
            ["v1", "catalog"] => (&[(Method::GET, Self::GetCatalog)], None),
            ["v1", "values"] => (&[(Method::POST, Self::FieldValues)], None),
            ["v1", "freshness"] => (&[(Method::GET, Self::Freshness)], None),
            ["v1", "capabilities"] => (&[(Method::GET, Self::Capabilities)], None),
            [".well-known", "accipiter-receipt-keys"] => {
                (&[(Method::GET, Self::ReceiptKeys)], None)
            }
            ["healthz"] => (&[(Method::GET, Self::Healthz)], None),
            ["readyz"] => (&[(Method::GET, Self::Readyz)], None),
            ["v1", "batch"] => return Asked::Later("createBatch"),
            ["v1", "requests", _, "result"] => return Asked::Later("getBatchResult"),
            _ => return Asked::Nothing,
        };
        functions
            .iter()
            .find(|(accepted, _)| accepted == method)
            .map_or(Asked::OtherMethod, |(_, function)| {
                Asked::Function(*function, identifier)
            })
    }
}

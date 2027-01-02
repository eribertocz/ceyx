//! The door of the laboratory: what every request passes before a function answers it, in the
//! order of Accipiter, and what the case makes go wrong.

use std::convert::Infallible;
use std::future::poll_fn;
use std::pin::Pin;
use std::sync::Arc;

use hyper::body::{Body, Bytes, Incoming};
use hyper::header::HeaderMap;
use hyper::{Request, Response};
use serde_json::json;
use tokio::time::sleep;

use crate::answer::{Answer, Content};
use crate::body::AnswerBody;
use crate::case::{Faults, Instead};
use crate::course::Course;
use crate::laboratory::Laboratory;
use crate::operation::{Asked, Operation};
use crate::person;
use crate::problem::Problem;
use crate::sessions::{Session, Wanted};
use crate::{discover, queries};

/// The person of a request without a token.
const NOBODY: &str = "-";

/// The largest body of a request (Accipiter REC-2.5).
const LARGEST_BODY: usize = 1_024 * 1_024;

/// The case closed the connection in place of an answer.
#[derive(Debug)]
pub(crate) struct Closed;

impl std::fmt::Display for Closed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the case closed the connection")
    }
}

impl std::error::Error for Closed {}

/// A request that passed the door.
pub(crate) struct Call {
    /// Its identifier.
    pub(crate) request_id: String,
    /// Who asks.
    pub(crate) person: String,
    /// The identifier in its path.
    pub(crate) identifier: Option<String>,
    /// Its parameters.
    pub(crate) parameters: String,
    /// The ticket in its header.
    ticket: Option<String>,
    /// The version of the catalog the caller has.
    pub(crate) if_none_match: Option<String>,
    /// Its body.
    pub(crate) body: Bytes,
}

/// The header `name` of `headers`, as text.
fn header(headers: &HeaderMap, name: &str) -> Option<String> {
    let value = headers.get(name)?;
    Some(value.to_str().unwrap_or_default().to_owned())
}

impl Call {
    /// The session of the ticket of the header, or of the one `in_body`; none without a ticket.
    ///
    /// # Errors
    ///
    /// The error of Accipiter for a ticket in both places, or one that is not valid.
    pub(crate) fn session(
        &self,
        laboratory: &Laboratory,
        in_body: Option<&str>,
    ) -> Result<Option<Session>, Problem> {
        let ticket = match (self.ticket.as_deref(), in_body) {
            (Some(_), Some(_)) => return Err(Problem::malformed("/session")),
            (one, other) => one.or(other),
        };
        ticket
            .map(|ticket| {
                laboratory
                    .sessions()
                    .find(Some(ticket), &self.person, false)
            })
            .transpose()
    }
}

/// Answers `request`.
///
/// # Errors
///
/// [`Closed`] when the case closes the connection in place of an answer.
pub(crate) async fn answer(
    laboratory: Arc<Laboratory>,
    request: Request<Incoming>,
) -> Result<Response<AnswerBody>, Closed> {
    let request_id = laboratory.new_identifier();
    let (operation, identifier) = match Operation::asked(request.method(), request.uri().path()) {
        Asked::Function(operation, identifier) => (operation, identifier),
        other => return Ok(outside(&laboratory, &request, &other, &request_id)),
    };
    let mut course = Course::new(Arc::clone(&laboratory), operation, request_id.clone());
    let answered = serve(&laboratory, request, &mut course, identifier).await;
    let (mut answer, faults) = match answered {
        Ok((answer, faults)) => (answer, faults),
        Err(Refused::Closed) => {
            course.end(crate::body::Ending::Cut);
            return Err(Closed);
        }
        Err(Refused::With(problem)) => {
            course.fail(&problem);
            (Answer::problem(&problem, &request_id), Faults::default())
        }
    };
    let is_result = matches!(answer.content, Content::Result(_) | Content::Stream(_));
    if let Some(members) = laboratory.case().members.get(&operation) {
        answer.put(members);
    }
    Ok(answer.response(&request_id, |body| {
        let body = match faults.middle {
            Some(middle) => body.with(middle),
            None => body,
        };
        let body = match operation {
            Operation::Query if is_result => body.until(course.stopped()),
            _ => body,
        };
        body.telling(move |ending| course.end(ending))
    }))
}

/// The answer of a request that asks for no function the laboratory has.
fn outside(
    laboratory: &Laboratory,
    request: &Request<Incoming>,
    asked: &Asked,
    request_id: &str,
) -> Response<AnswerBody> {
    let who = person::of(request.headers(), &laboratory.case());
    let problem = who.err().unwrap_or_else(|| match asked {
        Asked::Later(operation) => Problem::later(operation),
        Asked::OtherMethod => Problem::of("ACC_API_METHOD_NOT_ALLOWED"),
        Asked::Function(..) | Asked::Nothing => Problem::of("ACC_API_NOT_FOUND"),
    });
    Answer::problem(&problem, request_id).response(request_id, |body| body)
}

/// Why a request has no answer of its function.
enum Refused {
    /// An error.
    With(Problem),
    /// The connection is closed.
    Closed,
}

impl From<Problem> for Refused {
    fn from(problem: Problem) -> Self {
        Self::With(problem)
    }
}

/// Passes `request` through the door and answers it, with what is still to go wrong.
async fn serve(
    laboratory: &Arc<Laboratory>,
    request: Request<Incoming>,
    course: &mut Course,
    identifier: Option<String>,
) -> Result<(Answer, Faults), Refused> {
    let operation = course.operation;
    let person = admitted(laboratory, request.headers(), course)?;
    let (head, body) = request.into_parts();
    let call = Call {
        request_id: course.request_id.clone(),
        person,
        identifier,
        parameters: head.uri.query().unwrap_or_default().to_owned(),
        ticket: header(&head.headers, "accipiter-session"),
        if_none_match: header(&head.headers, "if-none-match"),
        body: read(body).await?,
    };
    // Only a query names a question, which a failure of the case may ask for.
    let asked = (operation == Operation::Query).then(|| {
        course.record(&call.person);
        queries::asked(laboratory, &call)
    });
    let names = match &asked {
        Some(Ok(asked)) => asked.prepared.names.as_slice(),
        _ => &[],
    };
    let faults = laboratory.case().faults(operation, &call.person, names);
    if let Some(time) = faults.slow {
        tokio::select! {
            () = sleep(time) => {}
            () = course.stopped() => return Err(Problem::of("ACC_REC_CANCELLED").into()),
        }
    }
    match &faults.instead {
        Some(Instead::Nothing) => return Err(Refused::Closed),
        Some(Instead::Refusal(problem)) => return Err(problem.clone().into()),
        None => {}
    }
    let answer = match asked {
        Some(asked) => queries::answer(laboratory, &call, &asked?, &faults)?,
        None => of_function(laboratory, &call, operation)?,
    };
    Ok((answer, faults))
}

/// The person of `headers`, whose request is written down and has its place in the limits.
fn admitted(
    laboratory: &Arc<Laboratory>,
    headers: &HeaderMap,
    course: &mut Course,
) -> Result<String, Problem> {
    let operation = course.operation;
    if !operation.needs_token() {
        laboratory.watch.came(operation, NOBODY);
        return Ok(NOBODY.to_owned());
    }
    let (who, limits) = {
        let case = laboratory.case();
        (person::of(headers, &case), case.limits)
    };
    laboratory
        .watch
        .came(operation, who.as_deref().unwrap_or(NOBODY));
    let person = who.inspect_err(|_| laboratory.watch.unexpected_token())?;
    if operation.is_limited() {
        course.turn = Some(laboratory.watch.admit(&person, &limits)?);
    }
    Ok(person)
}

/// The body of a request, whole.
async fn read(mut body: Incoming) -> Result<Bytes, Refused> {
    let mut read = Vec::new();
    while let Some(frame) = poll_fn(|context| Pin::new(&mut body).poll_frame(context)).await {
        if let Ok(data) = frame.map_err(|_| Refused::Closed)?.into_data() {
            read.extend_from_slice(&data);
        }
        if read.len() > LARGEST_BODY {
            return Err(Problem::of("ACC_REC_REQUEST_TOO_LARGE").into());
        }
    }
    Ok(read.into())
}

/// The answer of a function that is not a query.
fn of_function(
    laboratory: &Laboratory,
    call: &Call,
    operation: Operation,
) -> Result<Answer, Problem> {
    match operation {
        Operation::Healthz => Ok(Answer::of(200, Content::Nothing)),
        Operation::Readyz => {
            let status = if laboratory.case().not_ready {
                503
            } else {
                200
            };
            Ok(Answer::of(status, Content::Nothing))
        }
        Operation::ReceiptKeys => {
            let revoked = laboratory.case().revoked_receipt_keys.clone();
            Ok(Answer::document(laboratory.keys().document(&revoked)))
        }
        Operation::Capabilities => Ok(discover::capabilities(laboratory, call)),
        Operation::Freshness => Ok(discover::freshness(laboratory, call)),
        Operation::GetCatalog => discover::catalog(laboratory, call),
        Operation::FieldValues => discover::values(laboratory, call),
        Operation::GetReceipt => queries::receipt(laboratory, call),
        Operation::GetRequest => queries::status(laboratory, call, false),
        Operation::CancelRequest => queries::status(laboratory, call, true),
        Operation::Query => Err(Problem::unknown_query()),
        Operation::OpenSession
        | Operation::DescribeSession
        | Operation::CloseSession
        | Operation::SessionNews
        | Operation::RenewSession => of_session(laboratory, call, operation),
    }
}

/// The answer of a function of sessions.
fn of_session(
    laboratory: &Laboratory,
    call: &Call,
    operation: Operation,
) -> Result<Answer, Problem> {
    let current = laboratory.current();
    if operation == Operation::OpenSession {
        let wanted = Wanted::read(&call.body, false)?;
        let mut sessions = laboratory.sessions();
        sessions.check_publication(&wanted, &current)?;
        let session = Session::open(laboratory.new_identifier(), &call.person, current, wanted);
        return Ok(Answer::document(sessions.keep(session)));
    }
    let wanted = match operation {
        Operation::RenewSession => Wanted::read(&call.body, true)?,
        _ => Wanted::default(),
    };
    let ticket = call.ticket.as_deref();
    let may_be_expired = operation != Operation::CloseSession;
    let mut sessions = laboratory.sessions();
    let session = sessions.find(ticket, &call.person, may_be_expired)?;
    Ok(match operation {
        Operation::CloseSession => {
            sessions.close(ticket.unwrap_or_default());
            Answer::of(204, Content::Nothing)
        }
        Operation::SessionNews => Answer::document(json!({
            "session_id": session.id,
            "changed": session.changed(&current),
            "usable": !session.is_expired(),
        })),
        Operation::RenewSession => {
            let changed = session.changed(&current);
            let renewed = Session::open(laboratory.new_identifier(), &call.person, current, wanted);
            let mut description = sessions.keep(renewed);
            description["changed"] = json!(changed);
            Answer::document(description)
        }
        _ => Answer::document(session.description()),
    })
}

/// The answer to a case that cannot be taken, with the `reason`.
fn refused(reason: &str) -> Answer {
    Answer::of(400, Content::Document(json!({"error": reason})))
}

/// Answers a request to the control address: `PUT /case` takes a case, `DELETE /case` puts
/// everything as at the start, `GET /seen` says what was seen.
pub(crate) async fn control(
    laboratory: Arc<Laboratory>,
    request: Request<Incoming>,
) -> Result<Response<AnswerBody>, Infallible> {
    let (head, body) = request.into_parts();
    let answer = match (head.method.as_str(), head.uri.path()) {
        ("PUT", "/case") => match read(body).await.map(|body| serde_json::from_slice(&body)) {
            Ok(Ok(case)) => match laboratory.take_case(case) {
                Ok(()) => Answer::of(204, Content::Nothing),
                Err(reason) => refused(&reason),
            },
            Ok(Err(error)) => refused(&error.to_string()),
            Err(_) => refused("no body"),
        },
        ("DELETE", "/case") => {
            laboratory.start_again();
            Answer::of(204, Content::Nothing)
        }
        ("GET", "/seen") => {
            let mut seen = json!(laboratory.watch.seen());
            seen["running"] = laboratory.running();
            Answer::document(seen)
        }
        _ => Answer::of(404, Content::Nothing),
    };
    Ok(answer.response("-", |body| body))
}

//! `GET /admin/activity/download`: the records of the days from `from` to `to`, at most 31, as
//! `application/x-ndjson`, one `ceyx.activity_record` per line as a reader receives it, oldest
//! first (CON-67.7).
//!
//! The answer is streamed: the records of one day at a time are read and sent, never the whole
//! range in memory. It is read in the course of its request, and stops as soon as the answer is
//! closed (STO-3.17). It is not an export and is not recorded.

use ceyx_activity_log::read::{
    Filters, KeptSteps, MOST_PER_PAGE, Position, ReadRecord, read_page_keeping,
};
use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Instant, write_activity_record};
use ceyx_http_server::{Delivery, Download, EventSender, Reply, ReplyBody, Status};
use ceyx_storage::store::ObjectStore;
use ceyx_telemetry::within_request;

use super::days::DayRange;
use super::query::Query;
use super::routes::AdminRoutes;
use crate::activity::refusal::parameter_invalid;

/// The media type of the records downloaded (CON-67.7).
const RECORDS_MEDIA_TYPE: &str = "application/x-ndjson";

impl AdminRoutes<'_, '_> {
    /// The answer of `GET /admin/activity/download` (`from`, `to`).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] should the file name not be plain, which its form excludes.
    pub(super) fn download(&self, target: &str) -> Result<Reply, Failure> {
        let query = match Query::read(target, &["from", "to"]) {
            Ok(query) => query,
            Err(name) => return Ok(parameter_invalid(&name)),
        };
        let range = match DayRange::of(query.get("from"), query.get("to")) {
            Ok(range) => range,
            Err(invalid) => return Ok(parameter_invalid(invalid.name())),
        };
        let download =
            download_of(self.store, range, self.clock.wall_time()).ok_or_else(Failure::internal)?;
        Ok(Reply::new(Status::Ok, ReplyBody::Download(download)))
    }
}

/// The file of the records of `range` in `store`, asked at `now`, whose reads are calls of the
/// request that asks; `None` should its name not be plain, which its form excludes.
pub(super) fn download_of(
    store: &'static dyn ObjectStore,
    range: DayRange,
    now: WallTime,
) -> Option<Download> {
    let name = format!("ceyx-activity-{}-{}.ndjson", range.first(), range.last());
    Download::new(RECORDS_MEDIA_TYPE, &name, |sender| {
        within_request(async move {
            send_range(store, &range, now, &sender).await;
        })
    })
}

/// Sends the records of `range` through `sender`, one line each, oldest first, a day at a
/// time; it stops at the first failure of the store, and the download then ends short. The server
/// gives it up once the answer is closed.
async fn send_range(
    store: &dyn ObjectStore,
    range: &DayRange,
    now: WallTime,
    sender: &EventSender,
) {
    let kept = KeptSteps::default();
    for day in range.days() {
        let Ok(records) = records_of_day(store, (&kept, now), day).await else {
            return;
        };
        for record in records.iter().rev() {
            let mut line = canonical_bytes(&write_activity_record(record));
            line.push(b'\n');
            if sender.send(line).await == Delivery::Closed {
                return;
            }
        }
    }
}

/// The records of the UTC day `day`, newest first, as a reader receives them; the steps read are
/// held in `kept`; `now` is when the download was asked.
///
/// # Errors
///
/// The failure of the store; [`Failure::internal`] for a day outside the years Ceyx writes.
pub(super) async fn records_of_day(
    store: &dyn ObjectStore,
    (kept, now): (&KeptSteps, WallTime),
    day: &str,
) -> Result<Vec<ReadRecord>, Failure> {
    let next = following_day(day).ok_or_else(Failure::internal)?;
    let instant =
        |text: &str| Instant::parse(&format!("{text}T00:00:00Z")).ok_or_else(Failure::internal);
    let mut filters = Filters {
        from: Some(instant(day)?),
        to: Some(instant(&next)?),
        ..Filters::default()
    };
    let mut records = Vec::new();
    loop {
        let page = read_page_keeping(store, kept, now, &filters, MOST_PER_PAGE).await?;
        records.extend(page.records);
        match page.next {
            Some(next) => {
                filters.after = Some(Position {
                    at: next.at,
                    record_id: next.record_id,
                });
            }
            None => return Ok(records),
        }
    }
}

/// The day after `day`, `YYYY-MM-DD`.
pub(super) fn following_day(day: &str) -> Option<String> {
    let year: i32 = day.get(0..4)?.parse().ok()?;
    let month: u32 = day.get(5..7)?.parse().ok()?;
    let date: u32 = day.get(8..10)?.parse().ok()?;
    let last = match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let (year, month, date) = match (date < last, month < 12) {
        (true, _) => (year, month, date + 1),
        (false, true) => (year, month + 1, 1),
        (false, false) => (year + 1, 1, 1),
    };
    Some(format!("{year:04}-{month:02}-{date:02}"))
}

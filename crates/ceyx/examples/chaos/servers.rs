//! The real installation of a night: three servers over one store, each behind its own way to it
//! (`store_way.rs`), broken as PRF-9.1 says and verified by the commands of `ceyx`.

use std::collections::BTreeSet;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ceyx_clock_and_randomness::{Clock, WallTime};
use ceyx_http_client::{HttpClient, Method};
use tokio::net::TcpListener;

use crate::breakage::{Kind, SERVERS};
use crate::dice::Dice;
use crate::documents::{asked, item_of};
use crate::installation::browser::{Answer, Browser, Silence};
use crate::installation::configuration;
use crate::installation::json::text;
use crate::installation::process::{ServerProcess, free_port, run_to_end, write_configuration};
use crate::installation::session::Session;
use crate::ledger::Item;
use crate::settings::Settings;
use crate::store_way::StoreWay;
use crate::world::{Act, Answering, Outcome, World};

/// The first draw of the dice the ways to the store use; each has its own.
const WAY_STREAM: u64 = 100;

/// The first status of an answer that does not say whether the act was done (STO-3.8).
const STATUS_UNKNOWN: u16 = 500;

/// The codes of a server that could not serve and did nothing: it did not follow the feeds in
/// time (STO-5.10), or could not write the record of the act (CON-15.4).
const NOTHING_DONE: [&str; 2] = ["CYX_STO_INDEX_BEHIND", "CYX_ACT_UNAVAILABLE"];

/// The lists that together hold every item, with the most items of a page (CON-64).
const LISTS: [&str; 4] = [
    "/folders?limit=200",
    "/folders?limit=200&trash=true",
    "/entries?limit=200",
    "/entries?limit=200&trash=true",
];

/// The process of a server and what is known of it.
struct Running {
    /// The process; `None` while it is killed.
    process: Option<ServerProcess>,
    /// Whether it was ready since it started.
    was_ready: bool,
}

/// A server of the installation.
struct Server {
    /// Its number.
    number: usize,
    /// Its configuration.
    configuration: PathBuf,
    /// Where it prints.
    log: PathBuf,
    /// The browser at it.
    browser: Browser,
    /// Its way to the store.
    way: Arc<StoreWay>,
    /// Its process.
    running: Mutex<Running>,
}

impl Server {
    /// Its process, locked.
    fn running(&self) -> MutexGuard<'_, Running> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts its process.
    fn start(&self) -> std::io::Result<()> {
        let process = ServerProcess::start(&self.configuration, &self.log)?;
        let mut running = self.running();
        running.process = Some(process);
        running.was_ready = false;
        Ok(())
    }
}

/// The installation.
pub(crate) struct Servers {
    /// The servers.
    all: Vec<Server>,
    /// A configuration that reaches the store without a way that breaks: that of the commands.
    direct: PathBuf,
    /// The servers that ended by themselves once they were ready.
    fell: Mutex<Vec<String>>,
}

impl Servers {
    /// Starts the installation on the store of `settings`, under `prefix`, with its files in
    /// `folder` and groups for `teams`.
    ///
    /// # Errors
    ///
    /// What could not be opened.
    pub(crate) async fn start(
        settings: &Settings,
        (folder, prefix): (PathBuf, &str),
        teams: &[String],
        seed: u64,
        clock: Arc<dyn Clock>,
    ) -> Result<Self, String> {
        let told = |error: std::io::Error| error.to_string();
        std::fs::create_dir_all(&folder).map_err(told)?;
        let store = settings.address().ok_or("the endpoint is not an address")?;
        let http = HttpClient::new(Arc::clone(&clock)).map_err(|_| "no client of HTTP")?;
        let mut all = Vec::with_capacity(SERVERS);
        for number in 0..SERVERS {
            let stream = WAY_STREAM + u64::try_from(number).unwrap_or_default();
            let dice = Dice::new(seed, stream);
            let way = StoreWay::new(number, store, Arc::clone(&clock), dice);
            let (way, address) = open_way(way).await.map_err(told)?;
            let port = free_port().map_err(told)?;
            let storage = settings.storage(&format!("http://{address}"), prefix);
            let text = configuration::text(&storage, port, teams);
            let name = format!("server-{number}.toml");
            let server = Server {
                number,
                configuration: write_configuration(&folder, &name, &text).map_err(told)?,
                log: folder.join(format!("server-{number}.log")),
                browser: Browser::new(http.clone(), port),
                way,
                running: Mutex::new(Running {
                    process: None,
                    was_ready: false,
                }),
            };
            server.start().map_err(told)?;
            all.push(server);
        }
        let port = free_port().map_err(told)?;
        let storage = settings.storage(&format!("http://{store}"), prefix);
        let text = configuration::text(&storage, port, teams);
        let direct = write_configuration(&folder, "direct.toml", &text).map_err(told)?;
        Ok(Self {
            all,
            direct,
            fell: Mutex::default(),
        })
    }

    /// The browser at `server`.
    fn browser(&self, server: usize) -> &Browser {
        &self.all[server % self.all.len()].browser
    }
}

/// Opens `way` on a free port of the loopback address, and serves it.
async fn open_way(way: StoreWay) -> std::io::Result<(Arc<StoreWay>, SocketAddr)> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let way = Arc::new(way);
    tokio::spawn(Arc::clone(&way).serve(listener));
    Ok((way, address))
}

/// How the act that got `answer` ended.
fn outcome_of(answer: Result<Answer, Silence>) -> Outcome {
    let answer = match answer {
        Ok(answer) => answer,
        Err(Silence::NotAsked) => return Outcome::Refused("no connection".to_owned()),
        Err(Silence::NotAnswered) => return Outcome::Unknown("no answer".to_owned()),
    };
    if answer.is_done() {
        let request = answer.header("ceyx-request-id").next().map(str::to_owned);
        let item = answer.json().as_ref().and_then(item_of);
        return match (item, request) {
            (Some(item), Some(request)) => Outcome::Done(item, request),
            _ => Outcome::Unknown("an answer that is no item".to_owned()),
        };
    }
    let code = answer.code();
    if answer.status >= STATUS_UNKNOWN && !NOTHING_DONE.contains(&code.as_str()) {
        Outcome::Unknown(code)
    } else {
        Outcome::Refused(code)
    }
}

impl World for Servers {
    fn break_down(&self, kind: Kind) {
        for server in &self.all {
            server.way.break_down(kind);
            let mut running = server.running();
            match kind {
                Kind::Kill(killed) if killed == server.number => running.process = None,
                Kind::Clock(moved, ahead) if moved == server.number => {
                    if let Some(process) = &mut running.process {
                        process.move_clock(ahead);
                    }
                }
                _ => {}
            }
        }
    }

    fn mend(&self, kind: Kind) {
        for server in &self.all {
            server.way.mend(kind);
            match kind {
                Kind::Kill(killed) if killed == server.number => {
                    // One that does not start is started again by `is_ready`.
                    let _ = server.start();
                }
                Kind::Clock(moved, _) if moved == server.number => {
                    if let Some(process) = &mut server.running().process {
                        process.move_clock(0);
                    }
                }
                _ => {}
            }
        }
    }

    fn is_ready(&self, server: usize) -> Answering<'_, bool> {
        Box::pin(async move {
            let server = &self.all[server % self.all.len()];
            let has_ended = {
                let mut running = server.running();
                let ended = !running
                    .process
                    .as_mut()
                    .is_some_and(ServerProcess::is_running);
                if ended && running.was_ready && running.process.is_some() {
                    self.fell
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(format!("server {} ended by itself", server.number));
                }
                ended
            };
            if has_ended && server.start().is_err() {
                return false;
            }
            let answer = server.browser.open("/readyz").await;
            let ready = answer.is_ok_and(|answer| answer.is_done());
            if ready {
                server.running().was_ready = true;
            }
            ready
        })
    }

    fn sign_in<'a>(
        &'a self,
        server: usize,
        subject: &'a str,
        groups: &'a [&'a str],
    ) -> Answering<'a, Option<Session>> {
        Box::pin(self.browser(server).sign_in(subject, groups))
    }

    fn sign_out<'a>(&'a self, server: usize, session: &'a Session) -> Answering<'a, bool> {
        Box::pin(async move {
            let answer = self.browser(server).sign_out(session).await;
            answer.is_ok_and(|answer| answer.is_done())
        })
    }

    fn honors<'a>(&'a self, server: usize, session: &'a Session) -> Answering<'a, Option<bool>> {
        Box::pin(async move {
            let asked = self.browser(server).ask(Method::Get, "/me", session, None);
            let answer = asked.await.ok()?;
            match answer.status {
                200 => Some(true),
                401 => Some(false),
                _ => None,
            }
        })
    }

    fn act<'a>(
        &'a self,
        server: usize,
        session: &'a Session,
        act: &'a Act,
    ) -> Answering<'a, Outcome> {
        Box::pin(async move {
            let Some(asked) = asked(act) else {
                return Outcome::Refused("no such act".to_owned());
            };
            let body = Some((asked.media_type, asked.body));
            let answer = self
                .browser(server)
                .ask(asked.method, &asked.path, session, body);
            outcome_of(answer.await)
        })
    }

    fn library<'a>(
        &'a self,
        server: usize,
        session: &'a Session,
    ) -> Answering<'a, Result<Vec<Item>, String>> {
        Box::pin(async move {
            let mut items = Vec::new();
            for path in LISTS {
                let listed = self.browser(server).list(path, session).await?;
                items.extend(listed.iter().filter_map(item_of));
            }
            Ok(items)
        })
    }

    fn recorded<'a>(
        &'a self,
        server: usize,
        session: &'a Session,
        since: WallTime,
    ) -> Answering<'a, Result<BTreeSet<String>, String>> {
        Box::pin(async move {
            let from = since.rfc3339().unwrap_or_default();
            let path = format!("/activity?limit=200&from={from}");
            let records = self.browser(server).list(&path, session).await?;
            Ok(records
                .iter()
                .filter(|record| text(record, "outcome") == Some("done"))
                .filter_map(|record| text(record, "request_id").map(str::to_owned))
                .collect())
        })
    }

    fn verify(&self) -> Answering<'_, Vec<String>> {
        Box::pin(async move {
            let mut problems =
                std::mem::take(&mut *self.fell.lock().unwrap_or_else(PoisonError::into_inner));
            for command in [&["storage", "check"][..], &["activity", "verify"]] {
                let configuration = self.direct.clone();
                let run =
                    tokio::task::spawn_blocking(move || run_to_end(command, &configuration)).await;
                match run {
                    Ok(Ok((true, _))) => {}
                    Ok(Ok((false, printed))) => {
                        problems.push(format!("ceyx {} failed: {printed}", command.join(" ")));
                    }
                    _ => problems.push(format!("ceyx {} did not run", command.join(" "))),
                }
            }
            problems
        })
    }
}

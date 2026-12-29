//! How the laboratory is started.

use std::error::Error;
use std::path::PathBuf;

use ceyx_perf_fixtures::Fixture;

/// How the program is asked.
const USAGE: &str = "usage: laboratory [--fixtures <name>[,<name>...]] [--port <port>] \
     [--certificate <file> --key <file>] [--with-parent]";

/// What the laboratory is started with.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Arguments {
    /// The fixtures it answers from: the two dashboards when nobody says.
    pub(crate) fixtures: Vec<Fixture>,
    /// The port of Accipiter; any free one for zero.
    pub(crate) port: u16,
    /// The files of the certificate and its key, both PEM: then it serves HTTPS.
    pub(crate) certificate: Option<(PathBuf, PathBuf)>,
    /// Whether it ends when its standard input does, which is when the one that started it does.
    pub(crate) with_parent: bool,
}

impl Arguments {
    /// Reads `arguments`.
    ///
    /// # Errors
    ///
    /// How the program is asked, when they are not that.
    pub(crate) fn read(
        mut arguments: impl Iterator<Item = String>,
    ) -> Result<Self, Box<dyn Error>> {
        let mut read = Self {
            fixtures: vec![Fixture::DashboardA, Fixture::DashboardB],
            port: 0,
            certificate: None,
            with_parent: false,
        };
        let (mut certificate, mut key) = (None, None);
        while let Some(argument) = arguments.next() {
            if argument == "--with-parent" {
                read.with_parent = true;
                continue;
            }
            let value = arguments.next().ok_or(USAGE)?;
            match argument.as_str() {
                "--fixtures" => {
                    read.fixtures = value
                        .split(',')
                        .map(|name| Fixture::from_name(name).ok_or(USAGE))
                        .collect::<Result<_, _>>()?;
                }
                "--port" => read.port = value.parse()?,
                "--certificate" => certificate = Some(PathBuf::from(value)),
                "--key" => key = Some(PathBuf::from(value)),
                _ => return Err(USAGE.into()),
            }
        }
        read.certificate = match (certificate, key) {
            (Some(certificate), Some(key)) => Some((certificate, key)),
            (None, None) => None,
            _ => return Err(USAGE.into()),
        };
        Ok(read)
    }
}

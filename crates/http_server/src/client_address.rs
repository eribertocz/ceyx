//! The address of the client (ADM-8.3): the peer of the connection, or, when the peer is a
//! proxy the configuration trusts (`server.trusted_proxies`, CFG-2.3), the address that proxy
//! states. No other source of that address is believed.

use std::net::IpAddr;

use ceyx_contracts::error::Failure;

use crate::request::RequestHead;

/// The header where a trusted proxy states the addresses it forwards for.
const FORWARDED_FOR_HEADER: &str = "X-Forwarded-For";

/// The bits of an IPv4 address.
const IPV4_BITS: u8 = 32;

/// The bits of an IPv6 address.
const IPV6_BITS: u8 = 128;

/// A network: an address and the bits of its prefix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Network {
    /// The address of the network.
    address: IpAddr,
    /// The bits of its prefix.
    prefix: u8,
}

impl Network {
    /// The network written `text`: an address, or `<address>/<prefix>` (CFG-1.7).
    fn parse(text: &str) -> Option<Self> {
        let (address, prefix) = match text.split_once('/') {
            Some((address, prefix)) => (address.parse().ok()?, Some(prefix.parse().ok()?)),
            None => (text.parse().ok()?, None),
        };
        let width = bits_of(address);
        let prefix = prefix.unwrap_or(width);
        (prefix <= width).then_some(Self { address, prefix })
    }

    /// Whether `address` is in the network.
    fn contains(self, address: IpAddr) -> bool {
        let (network, address, width) = match (self.address, address) {
            (IpAddr::V4(network), IpAddr::V4(address)) => (
                u128::from(network.to_bits()),
                u128::from(address.to_bits()),
                IPV4_BITS,
            ),
            (IpAddr::V6(network), IpAddr::V6(address)) => {
                (network.to_bits(), address.to_bits(), IPV6_BITS)
            }
            _ => return false,
        };
        let host_bits = u32::from(width - self.prefix);
        let shift = |bits: u128| bits.checked_shr(host_bits).unwrap_or(0);
        shift(network) == shift(address)
    }
}

/// The bits of `address`.
const fn bits_of(address: IpAddr) -> u8 {
    match address {
        IpAddr::V4(_) => IPV4_BITS,
        IpAddr::V6(_) => IPV6_BITS,
    }
}

/// The proxies the configuration trusts for the address of the client (ADM-8.3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrustedProxies(Vec<Network>);

impl TrustedProxies {
    /// The proxies of the networks `texts`, each an address or a network in CIDR form.
    ///
    /// # Errors
    ///
    /// `CYX_INTERNAL` when a text is not a network: the configuration refuses it first
    /// (CFG-1.7).
    pub fn new<'text>(texts: impl IntoIterator<Item = &'text str>) -> Result<Self, Failure> {
        texts
            .into_iter()
            .map(|text| Network::parse(text).ok_or_else(Failure::internal))
            .collect::<Result<_, _>>()
            .map(Self)
    }

    /// Whether `address` is a trusted proxy.
    fn trusts(&self, address: IpAddr) -> bool {
        let address = address.to_canonical();
        self.0.iter().any(|network| network.contains(address))
    }

    /// The address of the client of a request `head` that came from `peer`. When `peer` is
    /// trusted, the hops of `X-Forwarded-For`, every line joined in order, are read from the
    /// right: each that is a trusted proxy is passed, and the first that is not is the client.
    /// A hop that is not an address stops the reading at the last trusted hop reached.
    #[must_use]
    pub fn client_address(&self, peer: IpAddr, head: &RequestHead) -> IpAddr {
        let mut client = peer.to_canonical();
        if !self.trusts(client) {
            return client;
        }
        let hops: Vec<&[u8]> = head
            .values(FORWARDED_FOR_HEADER)
            .flat_map(|line| line.split(|byte| *byte == b','))
            .map(<[u8]>::trim_ascii)
            .collect();
        for hop in hops.into_iter().rev() {
            let Some(address) = std::str::from_utf8(hop)
                .ok()
                .and_then(|hop| hop.parse::<IpAddr>().ok())
            else {
                break;
            };
            client = address.to_canonical();
            if !self.trusts(client) {
                break;
            }
        }
        client
    }
}

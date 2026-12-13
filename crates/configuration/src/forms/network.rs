//! The forms of values of 0.2.0 that name places of the network, and the color (CFG-1.7):
//! listening address, network and color.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The greatest port (CFG-1.7).
pub(crate) const LONGEST_PORT: u16 = 65_535;
/// The longest prefix of an IPv4 network, in bits.
const IPV4_BITS: u8 = 32;
/// The longest prefix of an IPv6 network, in bits.
const IPV6_BITS: u8 = 128;

/// The IP address and the port of the listening address `text`: `<IPv4>:<port>` or
/// `[<IPv6>]:<port>`, the host never a name and the port 1 to 65 535; `None` when it is not
/// in that form.
pub(crate) fn listening_address(text: &str) -> Option<(IpAddr, u16)> {
    let (host, port) = if let Some(inner) = text.strip_prefix('[') {
        let (host, port) = inner.split_once("]:")?;
        (IpAddr::V6(host.parse::<Ipv6Addr>().ok()?), port)
    } else {
        let (host, port) = text.rsplit_once(':')?;
        (IpAddr::V4(host.parse::<Ipv4Addr>().ok()?), port)
    };
    let port = decimal(port)?;
    let port = u16::try_from(port).ok().filter(|port| *port != 0)?;
    Some((host, port))
}

/// Whether `text` is a network: an IPv4 or IPv6 address, or `<address>/<prefix>` whose
/// prefix is at most the bits of the address and whose bits after the prefix are zero.
pub(crate) fn is_network(text: &str) -> bool {
    let Some((address, prefix)) = text.split_once('/') else {
        return text.parse::<IpAddr>().is_ok();
    };
    let Some(prefix) = decimal(prefix) else {
        return false;
    };
    match address.parse::<IpAddr>() {
        Ok(IpAddr::V4(address)) => {
            host_bits_are_zero(u128::from(address.to_bits()), IPV4_BITS, prefix)
        }
        Ok(IpAddr::V6(address)) => host_bits_are_zero(address.to_bits(), IPV6_BITS, prefix),
        Err(_) => false,
    }
}

/// Whether `prefix` is at most `width` and the bits of the `width`-bit `address` after the
/// first `prefix` are zero.
fn host_bits_are_zero(address: u128, width: u8, prefix: u32) -> bool {
    let Ok(prefix) = u8::try_from(prefix) else {
        return false;
    };
    if prefix > width {
        return false;
    }
    let host_bits = u32::from(width - prefix);
    let host_mask = 1_u128
        .checked_shl(host_bits)
        .map_or(u128::MAX, |bit| bit - 1);
    address & host_mask == 0
}

/// Whether `text` is a color: `#` and six lowercase hexadecimal digits.
pub(crate) fn is_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|digits| {
        digits.len() == 6
            && digits
                .bytes()
                .all(|digit| digit.is_ascii_digit() || (b'a'..=b'f').contains(&digit))
    })
}

/// Whether `address` is a loopback address: of `127.0.0.0/8`, or `::1`.
pub(crate) fn is_loopback(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => address.is_loopback(),
        IpAddr::V6(address) => address == Ipv6Addr::LOCALHOST,
    }
}

/// The number written by `text`: `0`, or decimal digits without a leading zero, that fits
/// in 32 bits; `None` otherwise.
fn decimal(text: &str) -> Option<u32> {
    let digits_only = !text.is_empty() && text.bytes().all(|digit| digit.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    (digits_only && !leading_zero)
        .then(|| text.parse().ok())
        .flatten()
}

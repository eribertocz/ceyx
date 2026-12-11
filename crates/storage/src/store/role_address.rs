//! The hosts the container credentials may be asked of (STO-4.21).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The container endpoint of the relative address.
const CONTAINER_HOST: Ipv4Addr = Ipv4Addr::new(169, 254, 170, 2);

/// The container endpoint of the pod identity agent.
const POD_IDENTITY_HOST: Ipv4Addr = Ipv4Addr::new(169, 254, 170, 23);

/// The container endpoint of the pod identity agent over IPv6, `fd00:ec2::23`.
const POD_IDENTITY_HOST_V6: Ipv6Addr = Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x23);

/// Whether the host of `address` is a loopback address, `localhost`, `169.254.170.2`,
/// `169.254.170.23` or `[fd00:ec2::23]`. An address that cannot be read is not allowed.
pub(super) fn is_allowed_container_address(address: &str) -> bool {
    host_of(address).is_some_and(|host| {
        if host.eq_ignore_ascii_case("localhost") {
            return true;
        }
        let ip = match host
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            Some(inside) => inside.parse::<Ipv6Addr>().map(IpAddr::V6),
            None => host.parse::<Ipv4Addr>().map(IpAddr::V4),
        };
        ip.is_ok_and(|ip| match ip {
            IpAddr::V4(v4) => v4.is_loopback() || v4 == CONTAINER_HOST || v4 == POD_IDENTITY_HOST,
            IpAddr::V6(v6) => v6.is_loopback() || v6 == POD_IDENTITY_HOST_V6,
        })
    })
}

/// The host of `address`, `http` or `https`, without its port; `None` when it has none or
/// names a user.
fn host_of(address: &str) -> Option<&str> {
    let rest = address
        .strip_prefix("http://")
        .or_else(|| address.strip_prefix("https://"))?;
    let authority = &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())];
    if authority.contains('@') {
        return None;
    }
    let host = if authority.starts_with('[') {
        &authority[..=authority.find(']')?]
    } else {
        authority.split(':').next()?
    };
    let port = &authority[host.len()..];
    let port_valid = port.is_empty()
        || port.strip_prefix(':').is_some_and(|digits| {
            !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
        });
    (!host.is_empty() && port_valid).then_some(host)
}

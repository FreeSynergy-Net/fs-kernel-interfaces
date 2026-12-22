//! Which addresses are public.
//!
//! Pattern: Specification - one pure check of an IP address against the ranges that never lead to a public host (moved from
//! `fs-events/src/ssrf.rs`, unchanged in what it refuses).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// `true` when `ip` is a global (public) address: not private, loopback, link-local, shared, documentation, multicast or reserved.
#[must_use]
pub fn is_global(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => global4(a),
        IpAddr::V6(a) => global6(a),
    }
}

fn global4(a: Ipv4Addr) -> bool {
    let o = a.octets();
    !(o[0] == 0
        || o[0] == 10
        || (o[0] == 100 && (64..128).contains(&o[1]))
        || o[0] == 127
        || (o[0] == 169 && o[1] == 254)
        || (o[0] == 172 && (16..32).contains(&o[1]))
        || (o[0] == 192 && o[1] == 0 && o[2] <= 2)
        || (o[0] == 192 && o[1] == 88 && o[2] == 99)
        || (o[0] == 192 && o[1] == 168)
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
        || (o[0] == 198 && o[1] == 51 && o[2] == 100)
        || (o[0] == 203 && o[1] == 0 && o[2] == 113)
        || o[0] >= 224)
}

fn embedded(hi: u16, lo: u16) -> Ipv4Addr {
    let [a, b] = hi.to_be_bytes();
    let [c, d] = lo.to_be_bytes();
    Ipv4Addr::new(a, b, c, d)
}

fn global6(a: Ipv6Addr) -> bool {
    let s = a.segments();
    if let Some(v4) = a.to_ipv4_mapped() {
        return global4(v4);
    }
    if a.is_unspecified() || a.is_loopback() {
        return false;
    }
    if s[0] & 0xfe00 == 0xfc00 || s[0] & 0xffc0 == 0xfe80 || s[0] & 0xff00 == 0xff00 {
        return false;
    }
    // 100::/64 (discard-only) and fec0::/10 (deprecated site-local) never lead to a public host.
    if (s[0] == 0x0100 && s[1..4].iter().all(|x| *x == 0)) || s[0] & 0xffc0 == 0xfec0 {
        return false;
    }
    // 2001:2::/48 (benchmarking), 2001:10::/28 and 2001:20::/28 (ORCHID): never public hosts.
    if s[0] == 0x2001 && (s[1] == 2 && s[2] == 0 || s[1] & 0xfff0 == 0x10 || s[1] & 0xfff0 == 0x20)
    {
        return false;
    }
    if s[0] == 0x2001 && (s[1] == 0 || s[1] == 0x0db8) {
        return false;
    }
    // 64:ff9b:1::/48 (RFC 8215, local-use NAT64) is local by definition: the whole /48 is refused.
    if s[0] == 0x64 && s[1] == 0xff9b && s[2] == 1 {
        return false;
    }
    if s[0] == 0x64 && s[1] == 0xff9b && s[2..6].iter().all(|x| *x == 0) {
        return global4(embedded(s[6], s[7]));
    }
    if s[0] == 0x2002 {
        return global4(embedded(s[1], s[2]));
    }
    if s[..6].iter().all(|x| *x == 0) {
        return global4(embedded(s[6], s[7]));
    }
    true
}

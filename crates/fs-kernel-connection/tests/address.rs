//! The address rule: the old feed behaviour and the Rev 5 floors of a source.

use std::net::IpAddr;

use fs_kernel_connection::{AddressRefusal, AddressRule, HostList, HostListProblem};

fn ip(text: &str) -> IpAddr {
    text.parse().expect("an address")
}

fn source() -> AddressRule {
    AddressRule::source(HostList::new(["data.example.org", "Tiles.Example.org"]).expect("hosts"))
}

fn resolved(rule: &AddressRule, url: &str, addresses: &[&str]) -> Result<(), AddressRefusal> {
    let list: Vec<IpAddr> = addresses.iter().map(|a| ip(a)).collect();
    rule.check(url, |_| list).map(|_| ())
}

#[test]
fn a_feed_takes_https_and_webcal_and_refuses_the_rest_as_before() {
    let feed = AddressRule::feed();
    assert!(feed.check_url("https://kalender.example.org/a.ics").is_ok());
    assert!(
        feed.check_url("webcal://kalender.example.org/a.ics")
            .is_ok()
    );
    assert_eq!(
        feed.check_url("http://example.org/").unwrap_err().code(),
        "url.scheme"
    );
    assert_eq!(
        feed.check_url("https://u:p@example.org/")
            .unwrap_err()
            .code(),
        "url.credentials"
    );
    assert_eq!(
        feed.check_url("https://localhost/").unwrap_err().code(),
        "url.private"
    );
    assert_eq!(
        feed.check_url("https://10.0.0.1/").unwrap_err().code(),
        "url.private"
    );
    assert_eq!(
        feed.check_url("https://[::1]/").unwrap_err().code(),
        "url.private"
    );
    assert_eq!(feed.check_url("https:///x").unwrap_err().code(), "url.host");
    assert!(feed.check_url("https://example.org:8443/x").is_ok());
}

#[test]
fn no_rule_connects_without_a_checked_address() {
    let feed = AddressRule::feed().check("https://a.example.org/", |_| vec![]);
    assert_eq!(feed.unwrap_err(), AddressRefusal::Unresolved);
    assert_eq!(
        AddressRule::feed().check_addresses(&[]),
        Err(AddressRefusal::Unresolved)
    );
    assert_eq!(
        source().check_addresses(&[]),
        Err(AddressRefusal::Unresolved)
    );
    // An IP literal is its own address.
    assert!(
        AddressRule::feed()
            .check("https://93.184.216.34/", |_| vec![])
            .is_ok()
    );
}

#[test]
fn a_source_goes_over_https_to_listed_hosts_only() {
    let rule = source();
    assert_eq!(
        resolved(&rule, "https://data.example.org/x", &["93.184.216.34"]),
        Ok(())
    );
    assert_eq!(
        resolved(&rule, "https://TILES.example.org/1/2/3", &["93.184.216.34"]),
        Ok(())
    );
    assert_eq!(
        resolved(&rule, "http://data.example.org/x", &["93.184.216.34"]),
        Err(AddressRefusal::Scheme)
    );
    assert_eq!(
        resolved(&rule, "webcal://data.example.org/x", &["93.184.216.34"]),
        Err(AddressRefusal::Scheme)
    );
    assert_eq!(
        resolved(&rule, "https://evil.example.net/x", &["93.184.216.35"]),
        Err(AddressRefusal::OffList)
    );
    assert_eq!(
        resolved(&rule, "https://a@data.example.org/x", &["93.184.216.34"]),
        Err(AddressRefusal::Credentials)
    );
    assert_eq!(
        resolved(&rule, "https://data.example.org:8443/x", &["93.184.216.34"]),
        Err(AddressRefusal::Port)
    );
}

#[test]
fn one_private_address_among_many_refuses_the_host() {
    let rule = source();
    let url = "https://data.example.org/x";
    assert_eq!(
        resolved(&rule, url, &["93.184.216.34", "127.0.0.1"]),
        Err(AddressRefusal::Private)
    );
    assert_eq!(
        resolved(&rule, url, &["93.184.216.34", "169.254.1.1"]),
        Err(AddressRefusal::Private)
    );
    assert_eq!(
        resolved(&rule, url, &["93.184.216.34", "fe80::1"]),
        Err(AddressRefusal::Private)
    );
    assert_eq!(
        resolved(&rule, url, &["10.1.2.3"]),
        Err(AddressRefusal::Private)
    );
    assert_eq!(
        resolved(&rule, url, &["::ffff:192.168.0.1"]),
        Err(AddressRefusal::Private)
    );
}

#[test]
fn a_source_host_that_resolved_to_nothing_is_refused() {
    assert_eq!(
        resolved(&source(), "https://data.example.org/x", &[]),
        Err(AddressRefusal::Unresolved)
    );
}

#[test]
fn a_refusal_is_a_word_never_the_address() {
    let err = source()
        .check_url("https://secret-host.example.org/token=abc")
        .unwrap_err();
    assert_eq!(err.code(), "url.off-list");
    assert!(!format!("{err:?}").contains("secret"));
}

#[test]
fn a_host_list_holds_plain_names_only() {
    assert_eq!(
        HostList::new(Vec::<&str>::new()).unwrap_err(),
        HostListProblem::Empty
    );
    assert_eq!(
        HostList::new(["*.example.org"]).unwrap_err(),
        HostListProblem::Wildcard
    );
    assert_eq!(
        HostList::new(["93.184.216.34"]).unwrap_err(),
        HostListProblem::IpLiteral
    );
    assert_eq!(
        HostList::new(["[::1]"]).unwrap_err(),
        HostListProblem::IpLiteral
    );
    assert_eq!(
        HostList::new(["example.org:443"]).unwrap_err(),
        HostListProblem::NotAPlainName
    );
    assert_eq!(
        HostList::new(["user@example.org"]).unwrap_err(),
        HostListProblem::NotAPlainName
    );
    assert_eq!(
        HostList::new(["https://example.org"]).unwrap_err(),
        HostListProblem::NotAPlainName
    );
    assert_eq!(
        HostList::new(["localhost"]).unwrap_err(),
        HostListProblem::BadName
    );
    assert_eq!(
        HostList::new(["-a.example.org"]).unwrap_err(),
        HostListProblem::BadName
    );
    let ok = HostList::new(["Data.Example.ORG"]).expect("a list");
    assert_eq!(ok.names(), ["data.example.org"]);
    assert!(ok.contains("DATA.example.org"));
}

#[test]
fn the_checked_host_is_the_host_the_carried_url_reports() {
    let rule = source();
    let same = [
        "https://data.example.org/x",
        "https://DATA.Example.ORG/x",
        "https://data%2eexample.org/x",
        "https://data.example.org:443/x",
    ];
    for text in same {
        let checked = rule
            .check_url(text)
            .unwrap_or_else(|e| panic!("{text}: {e:?}"));
        assert_eq!(Some(checked.host()), checked.url().host_str(), "{text}");
        assert_eq!(checked.host(), "data.example.org");
    }
}

#[test]
fn smuggling_forms_are_refused_or_read_as_the_client_reads_them() {
    let rule = source();
    let code = |t: &str| rule.check_url(t).unwrap_err();
    assert_eq!(
        code("https://data.example.org\\@evil.example.net/x"),
        AddressRefusal::Host
    );
    assert_eq!(
        code("https://evil.example.net\\.data.example.org/x"),
        AddressRefusal::Host
    );
    assert_eq!(
        code("https://evil%2eexample.net/x"),
        AddressRefusal::OffList
    );
    assert_eq!(
        code("https://d\u{e4}ta.example.org/x"),
        AddressRefusal::Host
    );
    assert_eq!(code("https://data.example.org./x"), AddressRefusal::Host);
    assert_eq!(code("https:data.example.org/x"), AddressRefusal::Host);
    assert_eq!(code("https://0x7f.1/x"), AddressRefusal::OffList);
    // The feed rule: a literal in any spelling is read as the client reads it.
    let feed = AddressRule::feed();
    assert_eq!(
        feed.check_url("https://0x7f.1/x").unwrap_err().code(),
        "url.private"
    );
    assert_eq!(
        feed.check_url("https://2130706433/x").unwrap_err().code(),
        "url.private"
    );
    // A backslash ends the authority, as in every client: the carried host is the one the client uses.
    let back = feed
        .check_url("https://a.example.org\\@b.example.org/")
        .unwrap();
    assert_eq!(back.host(), "a.example.org");
}

#[test]
fn site_local_and_discard_ipv6_are_not_global() {
    assert!(!fs_kernel_connection::is_global(ip("100::1")));
    assert!(!fs_kernel_connection::is_global(ip("100:0:0:0:ffff::1")));
    assert!(!fs_kernel_connection::is_global(ip("fec0::1")));
    assert!(!fs_kernel_connection::is_global(ip("feff::1")));
    assert!(fs_kernel_connection::is_global(ip("2606:4700::1111")));
    assert!(fs_kernel_connection::is_global(ip("100:0:0:1::1")));
}

#[test]
fn local_use_nat64_and_relay_anycast_are_not_global() {
    use fs_kernel_connection::is_global;
    assert!(!is_global(ip("64:ff9b:1::1")));
    assert!(!is_global(ip("64:ff9b:1:ffff:ffff:ffff:ffff:ffff")));
    assert!(is_global(ip("64:ff9b::808:808")));
    assert!(!is_global(ip("64:ff9b::7f00:1")));
    assert!(!is_global(ip("192.88.99.1")));
    assert!(!is_global(ip("192.88.99.255")));
    assert!(is_global(ip("192.88.98.1")));
}

#[test]
fn benchmarking_and_orchid_ranges_are_not_global() {
    use fs_kernel_connection::is_global;
    assert!(!is_global(ip("2001:2::1")));
    assert!(!is_global(ip("2001:2:0:ffff::1")));
    assert!(is_global(ip("2001:2:1::1")));
    assert!(!is_global(ip("2001:10::1")));
    assert!(!is_global(ip("2001:1f:ffff::1")));
    assert!(!is_global(ip("2001:20::1")));
    assert!(!is_global(ip("2001:2f::1")));
    assert!(is_global(ip("2001:30::1")));
    assert!(is_global(ip("2001:4860:4860::8888")));
}

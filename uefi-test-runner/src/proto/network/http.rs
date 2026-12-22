// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc::vec::Vec;
use core::net::Ipv4Addr;
use core::time::Duration;

use uefi::proto::network::http::{HttpBinding, HttpHelper};
use uefi::proto::network::ip4config2::Ip4Config2;
use uefi::{Handle, boot};

use uefi_raw::protocol::network::http::HttpStatusCode;
use uefi_raw::protocol::network::ip4_config2::Ip4Config2DataType;

/// How often [`fetch_http_with_retry`] tries a request before giving up.
const FETCH_ATTEMPTS: usize = 3;

/// Pause between two attempts, to let transient network errors such as
/// refused connections clear up.
const FETCH_RETRY_DELAY: Duration = Duration::from_secs(3);

/// Like [`fetch_http`], but retries failed requests.
fn fetch_http_with_retry(handle: Handle, url: &str) -> Option<Vec<u8>> {
    for attempt in 1..=FETCH_ATTEMPTS {
        if let Some(data) = fetch_http(handle, url) {
            return Some(data);
        }
        if attempt < FETCH_ATTEMPTS {
            warn!("http: attempt {attempt}/{FETCH_ATTEMPTS} for {url} failed, retrying ...");
            boot::stall(FETCH_RETRY_DELAY);
        }
    }
    None
}

fn fetch_http(handle: Handle, url: &str) -> Option<Vec<u8>> {
    info!("http: fetching {url} ...");

    let http_res = HttpHelper::new(handle);
    if let Err(e) = http_res {
        error!("http new: {e}");
        return None;
    }
    let mut http = http_res.unwrap();

    let res = http.configure();
    if let Err(e) = res {
        error!("http configure: {e}");
        return None;
    }

    let res = http.request_get(url);
    if let Err(e) = res {
        error!("http request: {e}");
        return None;
    }

    let res = http.response_first(true);
    if let Err(e) = res {
        error!("http response: {e}");
        return None;
    }

    let rsp = res.unwrap();
    if rsp.status != HttpStatusCode::STATUS_200_OK {
        error!("http server error: {:?}", rsp.status);
        return None;
    }
    let cl_hdr = rsp.headers.iter().find(|h| h.0 == "content-length");
    if cl_hdr.is_none() {
        // The only way to figure when your transfer is complete is to
        // get the content length header and count the bytes you got.
        // So missing header -> give up and pretend things are okay.
        warn!("no content length header, we might not have the whole body");
        return Some(rsp.body);
    };
    let cl_hdr = cl_hdr.unwrap();
    let Ok(cl) = cl_hdr.1.parse::<usize>() else {
        error!("parse content length ({})", cl_hdr.1);
        return None;
    };
    info!("http: size is {cl} bytes");

    let mut data = rsp.body;
    loop {
        if data.len() >= cl {
            break;
        }

        let res = http.response_more(&mut data);
        if let Err(e) = res {
            error!("read response: {e}");
            return None;
        }
    }

    Some(data)
}

/// URL with an IP literal, to check TCP and internet access without DNS.
/// Cloudflare's public resolver also serves HTTP and answers with a redirect.
const NO_DNS_URL: &str = "http://1.1.1.1/";

/// Logs the DNS servers that the interface got, typically via DHCP.
fn log_dns_servers(ip4: &mut Ip4Config2) {
    match ip4.get_data(Ip4Config2DataType::DNS_SERVER) {
        Ok(data) => {
            let servers = data
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&a| Ipv4Addr::from(a))
                .collect::<Vec<_>>();
            info!("DNS servers: {servers:?}");
        }
        Err(e) => warn!("DNS servers: {e}"),
    }
}

/// Logs whether an HTTP server answers without DNS. Helps to tell DNS
/// failures apart from TCP or routing failures when a request failed.
fn log_no_dns_check(handle: Handle) {
    let status = HttpHelper::new(handle).and_then(|mut http| {
        http.configure()?;
        http.request_get(NO_DNS_URL)?;
        http.response_first(true).map(|rsp| rsp.status)
    });
    match status {
        Ok(status) => info!("diagnostics: {NO_DNS_URL} answered with {status:?}"),
        Err(e) => error!("diagnostics: {NO_DNS_URL} failed: {e}"),
    }
}

pub fn test() {
    info!("Testing ip4 config2 + http protocols");

    let handles = boot::locate_handle_buffer(boot::SearchType::from_proto::<HttpBinding>())
        .expect("get nic handles");

    for h in handles.as_ref() {
        info!("nic: {}", h.device_path().expect("should have device path"));

        info!("Bring up interface (ip4 config2 protocol)");
        let mut ip4 = Ip4Config2::new(*h).expect("open ip4 config2 protocol");
        ip4.ifup().expect("acquire ipv4 address");
        log_dns_servers(&mut ip4);

        // hard to find web sites which still allow plain http these days ...
        info!("Testing HTTP");
        if fetch_http_with_retry(*h, "http://example.com/").is_none() {
            log_no_dns_check(*h);
            panic!("http request to http://example.com failed");
        }

        // Every host must support TLS 1.2 with RSA key exchange and serve an
        // RSA-only certificate chain: the aarch64 OVMF build has no EC
        // support in OpenSSL (-DEDK2_OPENSSL_NOEC=1).
        //
        // We don't control these hosts. The test fails if one of them changes
        // its TLS setup, moves to a CA that is missing in https/cacerts.bin,
        // or is down for longer than the retries cover. For the time being,
        // we accept that risk.
        //
        // request() -> ABORTED typically is a tls handshake error.
        // check the firmware log for details.
        let https_urls = [
            "https://example.com/",
            "https://raw.githubusercontent.com/rust-osdev/uefi-rs/refs/heads/main/Cargo.toml",
            "https://www.cloudflare.com/",
            "https://www.google.com/",
        ];

        info!("Testing HTTPS");
        let failed_urls = https_urls
            .iter()
            .filter(|url| fetch_http_with_retry(*h, url).is_none())
            .collect::<Vec<_>>();
        if !failed_urls.is_empty() {
            log_no_dns_check(*h);
        }
        assert!(
            failed_urls.is_empty(),
            "HTTPS requests failed: {failed_urls:?}"
        );

        info!("PASSED");
    }
}

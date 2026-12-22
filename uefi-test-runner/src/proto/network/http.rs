// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc::vec::Vec;
use core::time::Duration;

use uefi::proto::network::http::{HttpBinding, HttpHelper};
use uefi::proto::network::ip4config2::Ip4Config2;
use uefi::{Handle, boot};
use uefi_raw::protocol::network::ip4_config2::Ip4Config2DataType;

use uefi_raw::protocol::network::http::HttpStatusCode;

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

pub fn test() {
    info!("Testing ip4 config2 + http protocols");

    let handles = boot::locate_handle_buffer(boot::SearchType::from_proto::<HttpBinding>())
        .expect("get nic handles");

    for h in handles.as_ref() {
        info!("nic: {}", h.device_path().expect("should have device path"));

        info!("Bring up interface (ip4 config2 protocol)");
        let mut ip4 = Ip4Config2::new(*h).expect("open ip4 config2 protocol");
        ip4.ifup().expect("acquire ipv4 address");

        // hard to find web sites which still allow plain http these days ...
        info!("Testing HTTP");
        fetch_http_with_retry(*h, "http://example.com/")
            .expect("http request to http://example.com failed");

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
        assert!(
            failed_urls.is_empty(),
            "HTTPS requests failed: {failed_urls:?}"
        );

        info!("PASSED");
    }
}

/// Scratch: result of one diagnostic request.
fn probe(handle: Handle, url: &str) -> &'static str {
    let mut http = match HttpHelper::new(handle) {
        Ok(h) => h,
        Err(e) => {
            error!("HTTPDBG probe {url}: new: {e}");
            return "new-err";
        }
    };
    if let Err(e) = http.configure() {
        error!("HTTPDBG probe {url}: configure: {e}");
        return "configure-err";
    }
    if let Err(e) = http.request_get(url) {
        error!("HTTPDBG probe {url}: request: {e}");
        return if e.status() == uefi::Status::TIMEOUT {
            "request-timeout"
        } else {
            "request-err"
        };
    }
    match http.response_first(true) {
        Ok(rsp) => {
            info!("HTTPDBG probe {url}: status {:?}", rsp.status);
            "ok"
        }
        Err(e) => {
            error!("HTTPDBG probe {url}: response: {e}");
            "response-err"
        }
    }
}

fn log_addrs(ip4: &mut Ip4Config2, name: &str, ty: Ip4Config2DataType) {
    match ip4.get_data(ty) {
        Ok(data) => {
            let addrs = data
                .chunks_exact(4)
                .map(|c| alloc::format!("{}.{}.{}.{}", c[0], c[1], c[2], c[3]))
                .collect::<Vec<_>>();
            info!("HTTPDBG {name}: {addrs:?}");
        }
        Err(e) => info!("HTTPDBG {name}: error {e}"),
    }
}

/// Scratch: classify a failing HTTP request in CI.
pub fn debug_test() {
    let h = *boot::find_handles::<HttpBinding>()
        .expect("get nic handles")
        .first()
        .expect("nic");
    let mut ip4 = Ip4Config2::new(h).expect("open ip4 config2 protocol");
    ip4.ifup().expect("acquire ipv4 address");
    let info = ip4.get_interface_info().expect("interface info");
    info!(
        "HTTPDBG station={} subnet={}",
        info.station_addr, info.subnet_mask
    );
    log_addrs(&mut ip4, "gateway", Ip4Config2DataType::GATEWAY);
    log_addrs(&mut ip4, "dns", Ip4Config2DataType::DNS_SERVER);

    let first = probe(h, "http://example.com/");
    let (mut local, mut ip, mut again, mut later) = ("-", "-", "-", "-");
    if first != "ok" {
        // slirp maps its host address to the runner's loopback.
        local = probe(h, "http://192.168.17.2:8000/");
        ip = probe(h, "http://1.1.1.1/");
        again = probe(h, "http://example.com/");
        for _ in 0..5 {
            boot::stall(Duration::from_secs(3));
            later = probe(h, "http://example.com/");
            if later == "ok" {
                break;
            }
        }
    }
    info!("HTTPDBG RESULT first={first} local={local} ip={ip} again={again} later={later}");
}

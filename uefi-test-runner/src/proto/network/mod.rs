// SPDX-License-Identifier: MIT OR Apache-2.0

pub fn test() {
    info!("Testing Network protocols");

    // Run the SNP test first, as it uses the network device without the
    // firmware's network stack. This ensures that it does not depend on
    // the address configuration (DHCP) done by the other tests.
    snp::test();
    // Scratch: the full suite with the HTTP debug test.
    http::debug_test();
    pxe::test();
}

pub mod http;
mod pxe;
pub mod snp;

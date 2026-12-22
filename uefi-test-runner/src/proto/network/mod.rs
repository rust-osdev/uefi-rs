// SPDX-License-Identifier: MIT OR Apache-2.0

pub fn test() {
    info!("Testing Network protocols");

    // Run the SNP test first, as it uses the network device without the
    // firmware's network stack. This ensures that it does not depend on
    // the address configuration (DHCP) done by the other tests.
    snp::test();
    http::test();
    pxe::test();
}

pub mod http;
mod pxe;
pub mod snp;

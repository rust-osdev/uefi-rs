// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc::vec::Vec;
use core::net::{IpAddr, Ipv4Addr};
use core::time::Duration;
use smoltcp::wire::{
    ArpOperation, ArpPacket, ArpRepr, ETHERNET_HEADER_LEN, EthernetAddress, EthernetFrame,
    IPV4_HEADER_LEN, Ipv4Address, Ipv4Packet, UDP_HEADER_LEN, UdpPacket,
};
use uefi::boot::ScopedProtocol;
use uefi::proto::network::EfiMacAddr;
use uefi::proto::network::snp::{ReceiveFlags, SimpleNetwork};
use uefi::{Status, boot};
use uefi_raw::protocol::network::snp::NetworkState;

/// The MAC address configured for the interface.
const EXPECTED_MAC: [u8; 6] = [0x52, 0x54, 0, 0, 0, 0x1];
const ETHERNET_PROTOCOL_IPV4: u16 = 0x0800;
const ETHERNET_PROTOCOL_ARP: u16 = 0x0806;

/// How long to wait for a reply. QEMU's user network answers within
/// milliseconds, so this only matters if the reply gets lost.
const RECEIVE_TIMEOUT: Duration = Duration::from_secs(5);

/// Static IPv4 address of the interface.
///
/// This is the first address that the DHCP server of QEMU's user network
/// hands out, so it matches what other network tests get via DHCP.
const CLIENT_IP: Ipv4Address = Ipv4Address::new(192, 168, 17, 15);

/// Address of the host in QEMU's user network.
const HOST_IP: Ipv4Address = Ipv4Address::new(192, 168, 17, 2);

/// Request for the `EchoService`: the number of elements, then the elements.
const ECHO_REQUEST: [u8; 5] = [4, 1, 2, 3, 4];

/// Reply of the `EchoService` to [`ECHO_REQUEST`], with reversed elements.
const ECHO_REPLY: [u8; 5] = [4, 4, 3, 2, 1];

fn find_network_device() -> Option<ScopedProtocol<SimpleNetwork>> {
    let mut maybe_handle = None;

    let handles = boot::find_handles::<SimpleNetwork>().unwrap_or_default();

    // We iterate over all handles until we found the right network device.
    for handle in handles {
        let Ok(handle) = boot::open_protocol_exclusive::<SimpleNetwork>(handle) else {
            continue;
        };

        // Check media is present
        if !bool::from(handle.mode().media_present_supported)
            || !bool::from(handle.mode().media_present)
        {
            continue;
        }

        // Check MAC address
        let has_mac = handle.mode().current_address.0[0..6] == EXPECTED_MAC
            && handle.mode().permanent_address.0[0..6] == EXPECTED_MAC;
        if !has_mac {
            continue;
        }

        maybe_handle.replace(handle);
    }

    maybe_handle
}

/// Receives the next IPv4 packet and prints corresponding metadata.
///
/// Returns the length of the response.
fn receive(
    simple_network: &mut SimpleNetwork,
    buffer: &mut [u8],
) -> uefi::Result<usize, Option<usize>> {
    let mut recv_header_size = 0;
    let mut recv_src_mac = EfiMacAddr([0; 32]);
    let mut recv_dst_mac = EfiMacAddr([0; 32]);
    let mut recv_ethernet_protocol = 0;

    let res = simple_network.receive_blocking(
        buffer,
        Some(&mut recv_header_size),
        Some(&mut recv_src_mac),
        Some(&mut recv_dst_mac),
        Some(&mut recv_ethernet_protocol),
        Some(RECEIVE_TIMEOUT),
    );

    // To simplify debugging when receive an unexpected packet, we print the
    // necessary info. This is especially useful if an unexpected IPv4 or ARP
    // packet is received, which can easily happen when fiddling around with
    // this test.
    res.inspect(|_| {
        debug!("Received:");
        debug!("  src_mac       =  {:x?}", &recv_src_mac.0[0..6]);
        debug!("  dst_mac       =  {:x?}", &recv_dst_mac.0[0..6]);
        debug!("  ethernet_proto=0x{recv_ethernet_protocol:x?}");

        assert_eq!(
            recv_header_size,
            simple_network.mode().media_header_size as usize
        );

        // Assert the ethernet frame was sent to the expected interface.
        {
            // UEFI reports proper DST MAC
            assert_eq!(recv_dst_mac.0[0..6], EXPECTED_MAC);

            // Ethernet frame header reports proper DST MAC
            let recv_frame = smoltcp::wire::EthernetFrame::new_checked(&buffer).unwrap();
            assert_eq!(
                recv_frame.dst_addr(),
                smoltcp::wire::EthernetAddress::from_bytes(&EXPECTED_MAC)
            );
        }

        // Ensure that we do not accidentally get an ARP packet, which we
        // do not expect in this test.
        assert_eq!(recv_ethernet_protocol, ETHERNET_PROTOCOL_IPV4)
    })
}

/// Returns a buffer that can hold any packet of the network interface.
fn receive_buffer(simple_network: &SimpleNetwork) -> Vec<u8> {
    let mode = simple_network.mode();
    vec![0; (mode.media_header_size + mode.max_packet_size) as usize]
}

/// Broadcasts `frame` and waits until the transmission is complete.
///
/// Passing the media header size makes the firmware fill in the Ethernet
/// header: its station address as source, the broadcast address as
/// destination, and `ethernet_protocol` as ethertype.
fn transmit_broadcast(
    simple_network: &mut SimpleNetwork,
    frame: &mut [u8],
    ethernet_protocol: u16,
) {
    let header_size = simple_network.mode().media_header_size as usize;
    let broadcast_address = simple_network.mode().broadcast_address;
    simple_network
        .transmit_blocking(
            header_size,
            frame,
            None,
            Some(broadcast_address),
            Some(ethernet_protocol),
        )
        .expect("should transmit the frame");
}

/// Returns a gratuitous ARP request that announces [`CLIENT_IP`].
///
/// Nobody replies to it, so it is safe to send at any time.
fn arp_announcement() -> Vec<u8> {
    let arp = ArpRepr::EthernetIpv4 {
        operation: ArpOperation::Request,
        source_hardware_addr: EthernetAddress::from_bytes(&EXPECTED_MAC),
        source_protocol_addr: CLIENT_IP,
        target_hardware_addr: EthernetAddress::from_bytes(&[0; 6]),
        // Being equal to the source address makes this request gratuitous.
        target_protocol_addr: CLIENT_IP,
    };

    let mut frame = vec![0; ETHERNET_HEADER_LEN + arp.buffer_len()];
    arp.emit(&mut ArpPacket::new_unchecked(
        &mut frame[ETHERNET_HEADER_LEN..],
    ));
    frame
}

/// Announces [`CLIENT_IP`] with a gratuitous ARP request.
///
/// QEMU's user network only sends IPv4 packets to guest addresses in its
/// ARP table. Otherwise, it holds the packet back, sends an ARP request, and
/// drops the packet after one second. The table is filled by its DHCP server,
/// but this test uses a static address, so we announce it ourselves.
fn announce_client_ip(simple_network: &mut SimpleNetwork) {
    transmit_broadcast(
        simple_network,
        &mut arp_announcement(),
        ETHERNET_PROTOCOL_ARP,
    );
}

/// Returns a UDP packet with [`ECHO_REQUEST`] for the `EchoService` (created
/// by `cargo xtask run`).
fn echo_request() -> Vec<u8> {
    let udp_packet_len = UDP_HEADER_LEN + ECHO_REQUEST.len();
    let ipv4_packet_len = IPV4_HEADER_LEN + udp_packet_len;
    let mut buffer = vec![0u8; ETHERNET_HEADER_LEN + ipv4_packet_len];

    // Ethertype, SRC MAC, and DST MAC will be set by SNP's transmit().
    let mut frame = EthernetFrame::new_unchecked(buffer.as_mut_slice());

    let mut ipv4_packet = Ipv4Packet::new_unchecked(&mut frame.payload_mut()[0..ipv4_packet_len]);
    ipv4_packet.set_header_len(IPV4_HEADER_LEN as u8 /* no extensions */);
    ipv4_packet.set_total_len(ipv4_packet_len as u16);
    ipv4_packet.set_hop_limit(16);
    ipv4_packet.set_next_header(smoltcp::wire::IpProtocol::Udp);
    ipv4_packet.set_dont_frag(true);
    ipv4_packet.set_ident(0x1337);
    ipv4_packet.set_version(4);
    ipv4_packet.set_src_addr(CLIENT_IP);
    ipv4_packet.set_dst_addr(HOST_IP);

    let mut udp_packet = UdpPacket::new_unchecked(ipv4_packet.payload_mut());
    udp_packet.set_len(udp_packet_len as u16);
    udp_packet.set_src_port(21573);
    udp_packet.set_dst_port(21572);
    udp_packet.payload_mut().copy_from_slice(&ECHO_REQUEST);
    assert!(udp_packet.check_len().is_ok());

    udp_packet.fill_checksum(&CLIENT_IP.into(), &HOST_IP.into());
    // Do this last, as it depends on the other checksum.
    ipv4_packet.fill_checksum();
    assert!(ipv4_packet.check_len().is_ok());

    buffer
}

/// Asserts that `frame` contains the [`ECHO_REPLY`] of the `EchoService`.
fn assert_echo_reply(frame: &[u8]) {
    let frame = EthernetFrame::new_checked(frame).unwrap();
    let ipv4_packet = Ipv4Packet::new_checked(frame.payload()).unwrap();
    let udp_packet = UdpPacket::new_checked(ipv4_packet.payload()).unwrap();
    assert_eq!(udp_packet.payload(), &ECHO_REPLY);
}

/// Waits until the network interface recycles `buffer`.
fn wait_until_recycled(simple_network: &mut SimpleNetwork, buffer: &mut [u8]) {
    let recycled = loop {
        let recycled = simple_network
            .get_recycled_transmit_buffer_status()
            .expect("should get the recycled transmit buffer status");
        if let Some(recycled) = recycled {
            break recycled;
        }
    };
    assert_eq!(recycled.as_ptr(), buffer.as_mut_ptr());
}

/// Tests the non-blocking `transmit()` with manual recycling, and
/// `transmit_blocking()` while another transmission is pending.
fn test_transmit_recycling(simple_network: &mut SimpleNetwork) {
    let header_size = simple_network.mode().media_header_size as usize;
    let broadcast_address = simple_network.mode().broadcast_address;
    let mut pending = arp_announcement();

    // SAFETY: `pending` stays valid until it is recycled.
    unsafe {
        simple_network.transmit(
            header_size,
            &mut pending,
            None,
            Some(broadcast_address),
            Some(ETHERNET_PROTOCOL_ARP),
        )
    }
    .expect("should transmit the frame");
    wait_until_recycled(simple_network, &mut pending);

    // SAFETY: `pending` stays valid until it is recycled.
    unsafe {
        simple_network.transmit(
            header_size,
            &mut pending,
            None,
            Some(broadcast_address),
            Some(ETHERNET_PROTOCOL_ARP),
        )
    }
    .expect("should transmit the frame");
    let res = simple_network.transmit_blocking(
        header_size,
        &mut arp_announcement(),
        None,
        Some(broadcast_address),
        Some(ETHERNET_PROTOCOL_ARP),
    );
    match res {
        // `pending` was recycled while waiting.
        Err(err) if err.status() == Status::ABORTED => {
            debug!("The pending buffer was recycled first");
        }
        // The UEFI specification does not define the recycling order, so
        // `pending` may still be waiting for recycling.
        Ok(()) => {
            debug!("The pending buffer was not recycled yet");
            wait_until_recycled(simple_network, &mut pending);
        }
        Err(err) => panic!("unexpected error: {err}"),
    }
}

/// Tests that `receive()` reports the required size if the buffer is too
/// small.
fn test_receive_buffer_too_small(simple_network: &mut SimpleNetwork) {
    transmit_broadcast(simple_network, &mut echo_request(), ETHERNET_PROTOCOL_IPV4);

    // Larger than the media header, but smaller than the reply.
    let mut small_buffer = [0; 32];
    let err = simple_network
        .receive_blocking(
            &mut small_buffer,
            None,
            None,
            None,
            None,
            Some(RECEIVE_TIMEOUT),
        )
        .expect_err("the reply should not fit into the buffer");
    assert_eq!(err.status(), Status::BUFFER_TOO_SMALL);
    let required_size = err.data().expect("should report the required size");
    assert!(required_size > small_buffer.len());

    // The UEFI specification does not define whether the packet stays queued.
    let mut buffer = receive_buffer(simple_network);
    let res = simple_network.receive_blocking(
        &mut buffer,
        None,
        None,
        None,
        None,
        Some(Duration::from_millis(100)),
    );
    match res {
        Ok(len) => {
            debug!("The packet stayed queued");
            assert_eq!(len, required_size);
            assert_echo_reply(&buffer[..len]);
        }
        Err(err) => {
            debug!("The packet was dropped");
            assert_eq!(err.status(), Status::TIMEOUT);
        }
    }
}

/// Tests an exchange with the `EchoService`.
fn test_echo(simple_network: &mut SimpleNetwork) {
    transmit_broadcast(simple_network, &mut echo_request(), ETHERNET_PROTOCOL_IPV4);

    let mut buffer = receive_buffer(simple_network);
    let len = receive(simple_network, &mut buffer).expect("should receive the reply");
    debug!("Reply has {len} bytes");
    assert_echo_reply(&buffer[..len]);
}

/// Tests the mapping of an IPv4 multicast address to a MAC address.
fn test_mcast_ip_to_mac(simple_network: &SimpleNetwork) {
    // The MAC address consists of 01:00:5e and the lower 23 bits of the IPv4
    // address (RFC 1112, section 6.4).
    let mac = simple_network
        .mcast_ip_to_mac(false, IpAddr::V4(Ipv4Addr::new(224, 0, 0, 251)))
        .expect("should map the multicast address");
    assert_eq!(mac.0[0..6], [0x01, 0x00, 0x5e, 0x00, 0x00, 0xfb]);
}

/// Tests the Simple Network Protocol with the network device and the
/// `EchoService` that `cargo xtask run` provides.
pub fn test() {
    // The test requires the network device that `cargo xtask run` attaches.
    if cfg!(not(feature = "pxe")) {
        return;
    }

    info!("Testing the simple network protocol");

    // The handle to our specific network device, as the test requires also a
    // specific environment. We do not test all possible handles.
    let mut simple_network = find_network_device().unwrap_or_else(|| panic!(
        "Failed to find SNP handle for network device with MAC address {:x}:{:x}:{:x}:{:x}:{:x}:{:x}",
        EXPECTED_MAC[0],
        EXPECTED_MAC[1],
        EXPECTED_MAC[2],
        EXPECTED_MAC[3],
        EXPECTED_MAC[4],
        EXPECTED_MAC[5]
    ));

    assert_eq!(
        simple_network.mode().state,
        NetworkState::STOPPED,
        "Should be in stopped state"
    );

    simple_network
        .start()
        .expect("Failed to start Simple Network");

    simple_network
        .initialize(0, 0)
        .expect("Failed to initialize Simple Network");

    // edk2 virtio-net driver does not support statistics, so
    // allow UNSUPPORTED (same for collect_statistics below).
    let res = simple_network.reset_statistics();
    assert!(res == Ok(()) || res == Err(Status::UNSUPPORTED.into()));

    // Reading the interrupt status clears it
    simple_network.get_interrupt_status().unwrap();

    // Set receive filters
    simple_network
        .receive_filters(
            ReceiveFlags::UNICAST | ReceiveFlags::BROADCAST,
            ReceiveFlags::empty(),
            false,
            None,
        )
        .expect("Failed to set receive filters");

    test_mcast_ip_to_mac(&simple_network);
    test_transmit_recycling(&mut simple_network);

    announce_client_ip(&mut simple_network);

    // The gratuitous ARP request gets no reply, so nothing is received.
    let mut buffer = receive_buffer(&simple_network);
    let res = simple_network.receive_blocking(
        &mut buffer,
        None,
        None,
        None,
        None,
        Some(Duration::from_millis(100)),
    );
    assert_eq!(res.unwrap_err().status(), Status::TIMEOUT);

    test_receive_buffer_too_small(&mut simple_network);
    test_echo(&mut simple_network);

    // Get stats
    let res = simple_network.collect_statistics();
    match res {
        Ok(stats) => {
            info!("Stats: {stats:?}");

            // 4 ARP and 2 UDP frames were transmitted. Whether the reply that
            // did not fit into the buffer counts as received depends on the
            // firmware.
            assert_eq!(stats.tx_total_frames().unwrap(), 6);
            assert!(stats.rx_total_frames().unwrap() >= 1);
        }
        Err(e) => {
            if e == Status::UNSUPPORTED.into() {
                info!("Stats: unsupported.");
            } else {
                panic!("{e}");
            }
        }
    }

    // Leave the device in the state we found it in.
    simple_network
        .shutdown()
        .expect("should shut down the initialized device");
    simple_network
        .stop()
        .expect("should stop the started device");
    assert_eq!(simple_network.mode().state, NetworkState::STOPPED);

    // Opening the protocol exclusively disconnected the firmware's network
    // stack from the device. Reconnect it for the other network tests.
    let handle = simple_network.open_params().handle;
    drop(simple_network);
    boot::connect_controller(handle, &[], None, true)
        .expect("should reconnect the network stack to the device");
}

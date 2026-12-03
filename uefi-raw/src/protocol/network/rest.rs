// SPDX-License-Identifier: MIT OR Apache-2.0

//! REST protocols (UEFI 2.11 section 29.7).

use crate::protocol::network::http::HttpMessage;
use crate::time::Time;
use crate::{Guid, Status, guid};

/// REST protocol (`EFI_REST_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct RestProtocol {
    /// The caller must free the response's `data.response`, `header`, and
    /// `body`.
    pub send_receive: unsafe extern "efiapi" fn(
        this: *mut Self,
        request_message: *const HttpMessage,
        response_message: *mut HttpMessage,
    ) -> Status,

    pub get_service_time: unsafe extern "efiapi" fn(this: *mut Self, time: *mut Time) -> Status,
}

impl RestProtocol {
    pub const GUID: Guid = guid!("0db48a36-4e54-ea9c-9b09-1ea5be3a660b");
}

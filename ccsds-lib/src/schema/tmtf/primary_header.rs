use deku::{DekuRead, DekuWrite};
use serde::{Deserialize, Serialize};

use crate::schema::{TmtfDataFieldStatus, VirtualChannel};

#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize, DekuRead, DekuWrite)]
pub struct TmtfPrimaryHeader {
    /// This 2-bit field shall identify the data unit as a Transfer Frame defined by this Recommended Standard; it shall be set to ‘00’.
    #[deku(bits = "2")]
    pub version_number: u8,
    /// The Spacecraft Identifier shall provide the identification of the spacecraft which is associated with the data contained in the Transfer Frame.
    #[deku(bits = "10")]
    pub scid: u16,
    /// Bits 12–14 of the Transfer Frame Primary Header shall contain the VCID.
    #[deku(bits = "3")]
    pub vc_id: VirtualChannel,
    /// The Operational Control Field Flag shall indicate the presence or absence of the Operational Control Field.
    /// It shall be ‘1’ if the Operational Control Field is present;
    /// it shall be ‘0’ if the Operational Control Field is not present.
    #[deku(bits = "1")]
    pub ocf_flag: bool,
    /// This 8-bit field shall contain a sequential binary count (modulo-256) of each Transfer Frame transmitted within a specific Master Channel.
    #[deku(bits = "8")]
    pub master_channel_frame_count: u8,
    /// This 8-bit field shall contain a sequential binary count (modulo-256) of each Transfer Frame transmitted within a specific Virtual Channel.
    /// A re-setting of the Virtual Channel Frame Count before reaching 255 shall not take place unless it is unavoidable.
    #[deku(bits = "8")]
    pub vc_frame_count: u8,
    /// Bits 32–47 of the Transfer Frame Primary Header shall contain the Transfer Frame Data Field Status.
    pub data_field_status: TmtfDataFieldStatus,
}

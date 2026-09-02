use deku::{DekuRead, DekuWrite};
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize, DekuRead, DekuWrite)]
pub struct TmtfDataFieldStatus {
    /// The Transfer Frame Secondary Header Flag shall signal the presence or absence
    /// of the Transfer Frame Secondary Header. It shall be ‘1’ if a Transfer Frame Secondary
    /// Header is present; it shall be ‘0’ if a Transfer Frame Secondary Header is not present.
    #[deku(bits = "1")]
    pub secondary_header_flag: bool,
    /// The Synchronization Flag shall signal the type of data which are inserted into
    /// the Transfer Frame Data Field. It shall be ‘0’ if octet-synchronized and forward-ordered
    /// Packets or Idle Data are inserted; it shall be ‘1’ if a VCA_SDU is inserted.
    #[deku(bits = "1")]
    pub synch_flag: bool,
    /// Bit 34 of the Transfer Frame Primary Header shall contain the Packet Order Flag.
    #[deku(bits = "1")]
    pub packet_order_flag: bool,
    /// If the Synchronization Flag is set to ‘0’, the Segment Length Identifier shall be set to ‘11’.
    /// If the Synchronization Flag is set to ‘1’, then the Segment Length Identifier is undefined.
    #[deku(bits = "2")]
    pub segment_length_id: u8,
    #[deku(bits = "11")]
    pub first_header_pointer: u16,
}

use deku::{DekuRead, DekuWrite};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, DekuRead, DekuWrite)]
pub struct TmtfSecondaryHeader {
    /// Transfer Frame Secondary Header Version Number
    /// The Transfer Frame Secondary Header Version Number shall be set to ‘00’.
    #[deku(bits = "2")]
    pub version_number: u8,
    /// This sub-field shall contain the total length of the Transfer Frame Secondary
    /// Header in octets minus one, represented as a binary number.
    #[deku(bits = "6")]
    pub length: u8,
    /// Secondary Header Data Field.
    #[deku(count = "length")]
    pub data_field: Vec<u8>,
}

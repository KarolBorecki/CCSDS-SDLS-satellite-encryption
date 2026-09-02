use deku::{DekuRead, DekuWrite};
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize, DekuRead, DekuWrite)]
pub struct Ocf {
    /// a) the Type Flag shall be ‘0’ if the Operational Control Field holds a Type-1-Report
    /// which shall contain a Communications Link Control Word.
    /// b) the Type Flag shall be ‘1’ if the Operational Control Field holds a Type-2-Report.
    #[deku(bits = "1")]
    pub  type_flag: bool
}

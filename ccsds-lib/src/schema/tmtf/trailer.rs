use deku::{DekuRead, DekuWrite};
use serde::{Deserialize, Serialize};

use crate::schema::{FrameErrorControlField, Ocf};

#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize, DekuRead, DekuWrite)]
pub struct TmtfTrailer {
    pub ocf: Ocf,
    pub frame_error_control_field: FrameErrorControlField,
}

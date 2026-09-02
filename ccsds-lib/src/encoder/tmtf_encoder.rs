use arbitrary_int::u2;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use common_lib::utils::CyclicBuffer;

use crate::schema::{
    CcsdsTmtf, SpacecraftId, TmtfDataField, TmtfDataFieldStatus, TmtfPrimaryHeader,
    TmtfSecondaryHeader, TmtfTrailer, VirtualChannel,
};

#[derive(Debug, Clone)]
pub struct TmtfEncoder {
    scid: SpacecraftId,
    ocf_flag: bool,
    tmtf_version_number: u2,
    tmtf_sec_header_version_number: u2,
    master_frame_count: usize,
    virtual_channel_frame_count: HashMap<VirtualChannel, usize>,
    encoded_buffer: CyclicBuffer<CcsdsTmtf>,
}

pub impl TmtfEncoder {
    pub fn new(scid: SpacecraftId) -> Self {
        TmtfEncoder {
            scid,
            ocf_flag: true,                             // OCF = false not supported
            tmtf_version_number: u2::new(0),            // other versions not supported
            tmtf_sec_header_version_number: u2::new(0), // other versions not supported
            master_frame_count: 0,
            virtual_channel_frame_count: HashMap::new(),
        }
    }

    pub fn encode(
        &mut self,
        virtual_channel: VirtualChannel,
        data_field: TmtfDataField,
    ) -> Result<(), TmtfEncoder> {
        let vc_frame_count = self
            .virtual_channel_frame_count
            .get(&virtual_channel)
            .unwrap_or(&0);
        let data_field_status = TmtfDataFieldStatus {};
        let primary_header = TmtfPrimaryHeader {
            version_number: self.tmtf_version_number,
            scid: self.scid,
            vc_id: virtual_channel,
            ocf_flag: self.ocf_flag,
            master_channel_frame_count: self.master_frame_count,
            vc_frame_count,
            data_field_status,
        };
        let secondary_header = TmtfSecondaryHeader {};
        let trailer = match self.ocf_flag {
            true => Some(TmtfTrailer {}),
            false => None,
        };
        let frame = CcsdsTmtf {
            primary_header,
            secondary_header,
            data_field,
            trailer,
        };
        self.encoded_buffer.push(frame);
        Ok(())
    }
}

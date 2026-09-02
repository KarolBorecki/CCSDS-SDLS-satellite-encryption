use deku::{DekuRead, DekuWrite};
use serde::{Deserialize, Serialize};

use crate::schema::TmtfSecondaryHeader;
use crate::schema::{TmtfDataField, TmtfPrimaryHeader, TmtfTrailer};



#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CcsdsTmtf {
    primary_header: TmtfPrimaryHeader,
    secondary_header: TmtfSecondaryHeader,
    data_field: TmtfDataField,
    trailer: Option<TmtfTrailer>,
}

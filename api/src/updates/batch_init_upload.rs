use candid::CandidType;
use serde::{Deserialize, Serialize};

use super::init_upload::{Args as InitArgs, InitUploadError};

#[derive(Serialize, Deserialize, CandidType, Clone, Debug)]
pub struct Args {
    pub files: Vec<InitArgs>,
}

#[derive(Serialize, Deserialize, CandidType, Debug)]
pub struct BatchInitUploadResp {
    pub results: Vec<Result<(), InitUploadError>>,
}

pub type Response = BatchInitUploadResp;

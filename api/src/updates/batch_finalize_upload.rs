use candid::CandidType;
use serde::{Deserialize, Serialize};

use super::finalize_upload::{Args as FinalizeArgs, FinalizeUploadError};

#[derive(Serialize, Deserialize, CandidType, Clone, Debug)]
pub struct Args {
    pub files: Vec<FinalizeArgs>,
}

#[derive(Serialize, Deserialize, CandidType, Debug)]
pub struct BatchFinalizeUploadResp {
    pub results: Vec<Result<String, FinalizeUploadError>>,
}

pub type Response = BatchFinalizeUploadResp;

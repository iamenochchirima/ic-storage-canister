use candid::CandidType;
use serde::{Deserialize, Serialize};

use super::store_chunk::{Args as StoreChunkArgs, StoreChunkError};

#[derive(Serialize, Deserialize, CandidType, Clone, Debug)]
pub struct Args {
    pub chunks: Vec<StoreChunkArgs>,
}

#[derive(Serialize, Deserialize, CandidType, Debug)]
pub struct BatchStoreChunksResp {
    pub results: Vec<Result<(), StoreChunkError>>,
}

pub type Response = BatchStoreChunksResp;

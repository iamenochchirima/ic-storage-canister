use crate::types::storage;
use bity_ic_canister_state_macros::canister_state;
use bity_ic_storage_canister_api::{
    batch_finalize_upload, batch_init_upload, batch_store_chunks, cancel_upload, finalize_upload,
    init_upload, store_chunk,
};
use bity_ic_types::BuildVersion;
use bity_ic_types::{Cycles, TimestampMillis};
use bity_ic_utils::env::{CanisterEnv, Environment};
use bity_ic_utils::memory::MemorySize;
use candid::{CandidType, Nat, Principal};
use serde::{Deserialize, Serialize};

canister_state!(RuntimeState);

#[derive(Serialize, Deserialize)]
pub struct RuntimeState {
    pub env: CanisterEnv,
    pub data: Data,
}

impl RuntimeState {
    pub fn new(env: CanisterEnv, data: Data) -> Self {
        RuntimeState { env, data }
    }

    pub fn is_caller_governance_principal(&self) -> bool {
        self.data.authorized_principals.contains(&self.env.caller())
    }

    pub fn metrics(&self) -> Metrics {
        Metrics {
            canister_info: CanisterInfo {
                test_mode: self.env.is_test_mode(),
                now: self.env.now(),
                version: self.env.version(),
                commit_hash: self.env.commit_hash().to_string(),
                memory_used: MemorySize::used(),
                cycles_balance: self.env.cycles_balance(),
            },
            authorized_principals: self.data.authorized_principals.to_vec(),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Data {
    pub authorized_principals: Vec<Principal>,
    pub storage: storage::StorageData,
    pub http_cache: HttpCache,
    #[serde(default)]
    pub is_prod: bool,
}

impl Data {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        authorized_principals: Vec<Principal>,
        max_storage_size_wasm32: u128,
        is_prod: bool,
    ) -> Self {
        Self {
            authorized_principals: authorized_principals.into_iter().collect(),
            storage: storage::StorageData::new(max_storage_size_wasm32, is_prod),
            http_cache: HttpCache::default(),
            is_prod,
        }
    }
}

impl Data {
    pub fn init_upload(
        &mut self,
        data: init_upload::Args,
    ) -> Result<init_upload::InitUploadResp, init_upload::InitUploadError> {
        self.storage.init_upload(data)
    }

    pub fn store_chunk(
        &mut self,
        data: store_chunk::Args,
    ) -> Result<store_chunk::StoreChunkResp, store_chunk::StoreChunkError> {
        self.storage.store_chunk(data)
    }

    pub fn finalize_upload(
        &mut self,
        data: finalize_upload::Args,
    ) -> Result<finalize_upload::FinalizeUploadResp, finalize_upload::FinalizeUploadError> {
        self.storage.finalize_upload(data)
    }

    pub fn cancel_upload(
        &mut self,
        media_hash_id: String,
    ) -> Result<cancel_upload::CancelUploadResp, cancel_upload::CancelUploadError> {
        self.storage.cancel_upload(media_hash_id)
    }

    pub fn batch_init_upload(
        &mut self,
        data: batch_init_upload::Args,
    ) -> batch_init_upload::Response {
        self.storage.batch_init_upload(data)
    }

    pub fn batch_store_chunks(
        &mut self,
        data: batch_store_chunks::Args,
    ) -> batch_store_chunks::Response {
        self.storage.batch_store_chunks(data)
    }

    pub fn batch_finalize_upload(
        &mut self,
        data: batch_finalize_upload::Args,
    ) -> batch_finalize_upload::Response {
        self.storage.batch_finalize_upload(data)
    }
}

#[derive(CandidType, Serialize)]
pub struct Metrics {
    pub canister_info: CanisterInfo,
    pub authorized_principals: Vec<Principal>,
}

#[derive(CandidType, Deserialize, Serialize)]
pub struct CanisterInfo {
    pub now: TimestampMillis,
    pub test_mode: bool,
    pub version: BuildVersion,
    pub commit_hash: String,
    pub memory_used: MemorySize,
    pub cycles_balance: Cycles,
}
#[derive(CandidType, Deserialize, Serialize)]
pub struct HttpCache {
    pub current_size: Nat,
}

impl Default for HttpCache {
    fn default() -> Self {
        Self {
            current_size: Nat::from(0 as u64),
        }
    }
}

#[cfg(test)]
mod tests {}

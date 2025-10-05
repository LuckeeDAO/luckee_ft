use cosmwasm_std::{Deps, Addr, Uint128, WasmQuery, to_json_binary};

#[derive(serde::Deserialize)]
pub struct OwnerOfResponse {
    pub owner: String,
}

#[derive(serde::Deserialize)]
pub struct NftInfoResponse {
    pub token_uri: Option<String>,
}

use crate::error::ContractError;
use crate::msg::NftKind;

// NFT 合约查询消息
#[derive(serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NftQueryMsg {
    OwnerOf { token_id: u64 },
    NftInfo { token_id: u64 },
    TokenMeta { token_id: u64 },
}

// NFT 元数据响应
#[derive(serde::Deserialize)]
pub struct NftMetaResponse {
    pub kind: u8,
    pub scale_origin: Option<String>,
    pub physical_sku: Option<String>,
    pub crafted_from: Option<Vec<u64>>,
    pub series_id: Option<String>,
    pub collection_group_id: Option<String>,
    pub serial_in_series: Option<u32>,
}

pub fn calculate_exchange_amount(
    deps: Deps,
    nft_contract: &Addr,
    token_ids: &[u64],
    sender: &Addr,
) -> Result<Uint128, ContractError> {
    let mut total_amount = Uint128::zero();

    for &token_id in token_ids {
        // 查询 NFT 所有者
        let owner_query = WasmQuery::Smart {
            contract_addr: nft_contract.to_string(),
            msg: to_json_binary(&NftQueryMsg::OwnerOf { token_id })?,
        };
        let owner_response: OwnerOfResponse = deps.querier.query(&owner_query.into())?;
        
        if owner_response.owner != sender.to_string() {
            return Err(ContractError::nft_not_owned_by_sender());
        }

        // 查询 NFT 元数据
        let meta_query = WasmQuery::Smart {
            contract_addr: nft_contract.to_string(),
            msg: to_json_binary(&NftQueryMsg::TokenMeta { token_id })?,
        };
        let meta_response: NftMetaResponse = deps.querier.query(&meta_query.into())?;

        // 根据 NFT 类型计算兑换数量
        let nft_kind = NftKind::from_u8(meta_response.kind)
            .ok_or_else(|| ContractError::invalid_nft_kind())?;
        
        let rate = nft_kind.exchange_rate();
        total_amount += rate;
    }

    Ok(total_amount)
}

pub fn burn_nfts(
    deps: Deps,
    nft_contract: &Addr,
    token_ids: &[u64],
    sender: &Addr,
) -> Result<(), ContractError> {
    // 验证所有 NFT 都属于发送者
    for &token_id in token_ids {
        let owner_query = WasmQuery::Smart {
            contract_addr: nft_contract.to_string(),
            msg: to_json_binary(&NftQueryMsg::OwnerOf { token_id })?,
        };
        let owner_response: OwnerOfResponse = deps.querier.query(&owner_query.into())?;
        
        if owner_response.owner != sender.to_string() {
            return Err(ContractError::nft_not_owned_by_sender());
        }
    }

    // 注意：实际的 NFT 销毁需要在执行消息中通过外部调用完成
    // 这里只是验证所有权
    Ok(())
}

pub fn query_nft_info(
    deps: Deps,
    nft_contract: &Addr,
    token_id: u64,
) -> Result<NftMetaResponse, ContractError> {
    let meta_query = WasmQuery::Smart {
        contract_addr: nft_contract.to_string(),
        msg: to_json_binary(&NftQueryMsg::TokenMeta { token_id })?,
    };
    let meta_response: NftMetaResponse = deps.querier.query(&meta_query.into())
        .map_err(|_| ContractError::nft_not_found())?;

    Ok(meta_response)
}

pub fn query_nft_owner(
    deps: Deps,
    nft_contract: &Addr,
    token_id: u64,
) -> Result<String, ContractError> {
    let owner_query = WasmQuery::Smart {
        contract_addr: nft_contract.to_string(),
        msg: to_json_binary(&NftQueryMsg::OwnerOf { token_id })?,
    };
    let owner_response: OwnerOfResponse = deps.querier.query(&owner_query.into())
        .map_err(|_| ContractError::nft_not_found())?;

    Ok(owner_response.owner)
}

pub fn validate_nft_ownership(
    deps: Deps,
    nft_contract: &Addr,
    token_ids: &[u64],
    expected_owner: &Addr,
) -> Result<(), ContractError> {
    for &token_id in token_ids {
        let owner = query_nft_owner(deps, nft_contract, token_id)?;
        if owner != expected_owner.to_string() {
            return Err(ContractError::nft_not_owned_by_sender());
        }
    }
    Ok(())
}

pub fn get_nft_kind_from_token_id(
    deps: Deps,
    nft_contract: &Addr,
    token_id: u64,
) -> Result<NftKind, ContractError> {
    let meta = query_nft_info(deps, nft_contract, token_id)?;
    NftKind::from_u8(meta.kind)
        .ok_or_else(|| ContractError::invalid_nft_kind())
}


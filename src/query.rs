use cosmwasm_std::{Deps, StdResult, Order, Uint128};
use cw_storage_plus::Bound;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct QueryAllowanceInfo {
    pub spender: String,
    pub allowance: Uint128,
    pub expires: Option<crate::state::Expiration>,
}

use crate::msg::{
    NftContractResponse, ExchangeRateResponse, AllExchangeRatesResponse, ConfigResponse,
    NftKind, BalanceResponse, TokenInfoResponse, MinterResponse, AllAccountsResponse,
    AllAllowancesResponse, AllowanceResponse,
};
use crate::state::{
    CONFIG, TOKEN_INFO, BALANCES, ALLOWANCES,
    get_exchange_rate, get_all_exchange_rates,
};

pub fn query_balance(deps: Deps, address: String) -> StdResult<BalanceResponse> {
    let address = deps.api.addr_validate(&address)?;
    let balance = BALANCES.may_load(deps.storage, &address)?.unwrap_or_default();
    Ok(BalanceResponse { balance })
}

pub fn query_token_info(deps: Deps) -> StdResult<TokenInfoResponse> {
    let info = TOKEN_INFO.load(deps.storage)?;
    Ok(TokenInfoResponse {
        name: info.name,
        symbol: info.symbol,
        decimals: info.decimals,
        total_supply: info.total_supply,
    })
}

pub fn query_minter(deps: Deps) -> StdResult<MinterResponse> {
    let info = TOKEN_INFO.load(deps.storage)?;
    Ok(MinterResponse {
        minter: info.mint.as_ref().map(|m| m.minter.to_string()),
        cap: info.mint.and_then(|m| m.cap),
    })
}

pub fn query_allowance(deps: Deps, owner: String, spender: String) -> StdResult<AllowanceResponse> {
    let owner_addr = deps.api.addr_validate(&owner)?;
    let spender_addr = deps.api.addr_validate(&spender)?;
    let allowance = ALLOWANCES.may_load(deps.storage, (&owner_addr, &spender_addr))?.unwrap_or(crate::state::AllowanceInfo {
        allowance: Uint128::zero(),
        expires: crate::state::Expiration::Never {},
    });
    Ok(AllowanceResponse {
        allowance: allowance.allowance,
        expires: Some(allowance.expires),
    })
}

pub fn query_all_allowances(
    deps: Deps,
    owner: String,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<AllAllowancesResponse> {
    let owner_addr = deps.api.addr_validate(&owner)?;
    let limit = limit.unwrap_or(30).min(30) as usize;
    let start_after = start_after.map(|addr| deps.api.addr_validate(&addr)).transpose()?;

    let start_bound = if let Some(addr) = &start_after {
        Some(Bound::exclusive(addr))
    } else {
        None
    };

    let allowances: StdResult<Vec<_>> = ALLOWANCES
        .prefix(&owner_addr)
        .range(deps.storage, start_bound, None, Order::Ascending)
        .take(limit)
        .map(|item| {
            let (spender, allowance) = item?;
            Ok(QueryAllowanceInfo {
                spender: spender.to_string(),
                allowance: allowance.allowance,
                expires: Some(allowance.expires),
            })
        })
        .collect();

    Ok(AllAllowancesResponse {
        allowances: allowances?,
    })
}

pub fn query_all_accounts(
    deps: Deps,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<AllAccountsResponse> {
    let limit = limit.unwrap_or(30).min(30) as usize;
    let start_after = start_after.map(|addr| deps.api.addr_validate(&addr)).transpose()?;

    let start_bound = if let Some(addr) = &start_after {
        Some(Bound::exclusive(addr))
    } else {
        None
    };

    let accounts: StdResult<Vec<_>> = BALANCES
        .range(deps.storage, start_bound, None, Order::Ascending)
        .take(limit)
        .map(|item| {
            let (addr, _) = item?;
            Ok(addr.to_string())
        })
        .collect();

    Ok(AllAccountsResponse {
        accounts: accounts?,
    })
}

pub fn query_nft_contract(deps: Deps) -> StdResult<NftContractResponse> {
    let config = CONFIG.load(deps.storage)?;
    Ok(NftContractResponse {
        contract: config.nft_contract.map(|addr| addr.to_string()),
    })
}

pub fn query_exchange_rate(deps: Deps, nft_kind: NftKind) -> StdResult<ExchangeRateResponse> {
    let rate = get_exchange_rate(deps.storage, &nft_kind)?;
    Ok(ExchangeRateResponse {
        nft_kind,
        rate,
    })
}

pub fn query_all_exchange_rates(deps: Deps) -> StdResult<AllExchangeRatesResponse> {
    let rates_data = get_all_exchange_rates(deps.storage)?;
    let rates: Vec<ExchangeRateResponse> = rates_data
        .into_iter()
        .filter_map(|(kind_value, rate)| {
            NftKind::from_u8(kind_value).map(|nft_kind| ExchangeRateResponse {
                nft_kind,
                rate,
            })
        })
        .collect();

    Ok(AllExchangeRatesResponse { rates })
}

pub fn query_config(deps: Deps) -> StdResult<ConfigResponse> {
    let config = CONFIG.load(deps.storage)?;
    Ok(ConfigResponse {
        name: config.name,
        symbol: config.symbol,
        decimals: config.decimals,
        total_supply: config.total_supply,
        max_supply: config.max_supply,
        owner: config.owner.to_string(),
        minter: config.minter.to_string(),
        nft_contract: config.nft_contract.map(|addr| addr.to_string()),
        blind_box_contract: config.blind_box_contract.to_string(),
    })
}

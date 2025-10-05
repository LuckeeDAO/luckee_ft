use cosmwasm_std::{
    entry_point, to_json_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128,
};
use cw2::set_contract_version;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg};
use crate::state::{Config, CONFIG, TOKEN_INFO, BALANCES};
use crate::referral::initialize_referral_config;

// version info for migration info
const CONTRACT_NAME: &str = "luckee-ft";
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, schemars::JsonSchema)]
pub struct TokenInfo {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub total_supply: Uint128,
    pub mint: Option<MinterData>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, schemars::JsonSchema)]
pub struct MinterData {
    pub minter: cosmwasm_std::Addr,
    pub cap: Option<Uint128>,
}

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    // 验证只有盲盒合约可以实例化
    // 这里需要从环境或其他方式获取盲盒合约地址进行验证
    // 暂时跳过验证，在实际部署时通过脚本控制
    
    let config = Config {
        name: msg.name.clone(),
        symbol: msg.symbol.clone(),
        decimals: msg.decimals,
        total_supply: msg.initial_supply,
        max_supply: Uint128::new(1_000_000_000_000_000), // 10亿代币（6位小数）
        owner: info.sender.clone(),
        minter: deps.api.addr_validate(&msg.minter)?,
        nft_contract: msg.nft_contract.map(|addr| deps.api.addr_validate(&addr)).transpose()?,
        blind_box_contract: info.sender.clone(), // 实例化者
    };

    CONFIG.save(deps.storage, &config)?;

    // 初始化推荐系统
    initialize_referral_config(deps.storage)?;

    // 初始化代币信息
    let token_info = TokenInfo {
        name: msg.name,
        symbol: msg.symbol,
        decimals: msg.decimals,
        total_supply: msg.initial_supply,
        mint: Some(MinterData {
            minter: config.minter.clone(),
            cap: Some(config.max_supply),
        }),
    };
    TOKEN_INFO.save(deps.storage, &token_info)?;

    // 设置初始供应量
    if !msg.initial_supply.is_zero() {
        BALANCES.save(deps.storage, &info.sender, &msg.initial_supply)?;
    }

    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("owner", info.sender)
        .add_attribute("minter", config.minter)
        .add_attribute("initial_supply", msg.initial_supply))
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::Transfer { recipient, amount } => {
            crate::execute::execute_transfer(deps, env, info, recipient, amount)
        }
        ExecuteMsg::TransferFrom { owner, recipient, amount } => {
            crate::execute::execute_transfer_from(deps, env, info, owner, recipient, amount)
        }
        ExecuteMsg::Send { contract, amount, msg } => {
            crate::execute::execute_send(deps, env, info, contract, amount, msg)
        }
        ExecuteMsg::SendFrom { owner, contract, amount, msg } => {
            crate::execute::execute_send_from(deps, env, info, owner, contract, amount, msg)
        }
        ExecuteMsg::Burn { amount } => crate::execute::execute_burn(deps, env, info, amount),
        ExecuteMsg::BurnFrom { owner, amount } => {
            crate::execute::execute_burn_from(deps, env, info, owner, amount)
        }
        ExecuteMsg::Mint { recipient, amount } => {
            crate::execute::execute_mint(deps, env, info, recipient, amount)
        }
        ExecuteMsg::IncreaseAllowance { spender, amount } => {
            crate::execute::execute_increase_allowance(deps, env, info, spender, amount)
        }
        ExecuteMsg::DecreaseAllowance { spender, amount } => {
            crate::execute::execute_decrease_allowance(deps, env, info, spender, amount)
        }
        ExecuteMsg::SetNftContract { contract } => {
            crate::execute::execute_set_nft_contract(deps, env, info, contract)
        }
        ExecuteMsg::ExchangeNft { token_ids } => {
            crate::execute::execute_exchange_nft(deps, env, info, token_ids)
        }
        ExecuteMsg::BatchExchangeNft { exchanges } => {
            crate::execute::execute_batch_exchange_nft(deps, env, info, exchanges)
        }
        ExecuteMsg::UpdateMinter { minter } => {
            crate::execute::execute_update_minter(deps, env, info, minter)
        }
        ExecuteMsg::UpdateOwner { owner } => {
            crate::execute::execute_update_owner(deps, env, info, owner)
        }
        ExecuteMsg::SetReferrer { referrer } => {
            crate::referral::execute_set_referrer(deps, env, info, referrer)
        }
        ExecuteMsg::UpdateReferralConfig { config } => {
            crate::execute::execute_update_referral_config(deps, env, info, config)
        }
    }
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::Balance { address } => to_json_binary(&crate::query::query_balance(deps, address)?),
        QueryMsg::TokenInfo {} => to_json_binary(&crate::query::query_token_info(deps)?),
        QueryMsg::Minter {} => to_json_binary(&crate::query::query_minter(deps)?),
        QueryMsg::Allowance { owner, spender } => {
            to_json_binary(&crate::query::query_allowance(deps, owner, spender)?)
        }
        QueryMsg::AllAllowances { owner, start_after, limit } => {
            to_json_binary(&crate::query::query_all_allowances(deps, owner, start_after, limit)?)
        }
        QueryMsg::AllAccounts { start_after, limit } => {
            to_json_binary(&crate::query::query_all_accounts(deps, start_after, limit)?)
        }
        QueryMsg::NftContract {} => to_json_binary(&crate::query::query_nft_contract(deps)?),
        QueryMsg::ExchangeRate { nft_kind } => {
            to_json_binary(&crate::query::query_exchange_rate(deps, nft_kind)?)
        }
        QueryMsg::AllExchangeRates {} => to_json_binary(&crate::query::query_all_exchange_rates(deps)?),
        QueryMsg::Config {} => to_json_binary(&crate::query::query_config(deps)?),
        QueryMsg::ReferralConfig {} => to_json_binary(&crate::referral::query_referral_config(deps)?),
        QueryMsg::ReferralStats { address } => to_json_binary(&crate::referral::query_referral_stats(deps, address)?),
        QueryMsg::ReferralRelation { address } => to_json_binary(&crate::referral::query_referral_relation(deps, address)?),
        QueryMsg::ReferralLeaderboard { limit } => to_json_binary(&crate::referral::query_referral_leaderboard(deps, limit)?),
        QueryMsg::ReferralEligibility { referrer, referee } => to_json_binary(&crate::referral::query_referral_eligibility(deps, referrer, referee)?),
    }
}
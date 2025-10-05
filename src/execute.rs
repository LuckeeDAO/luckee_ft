use cosmwasm_std::{
    DepsMut, Env, MessageInfo, Response, Uint128, Binary, WasmMsg,
    to_json_binary,
};
use cw20::Cw20ReceiveMsg;

use crate::error::ContractError;
use crate::msg::NftExchange;
use crate::state::{
    CONFIG, TOKEN_INFO, BALANCES, ALLOWANCES,
};
use crate::referral::{distribute_referral_rewards, update_transaction_pattern};

pub fn execute_transfer(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    recipient: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    let recipient_addr = deps.api.addr_validate(&recipient)?;
    let sender_addr = info.sender.clone();

    // 检查发送者余额
    let sender_balance = BALANCES.load(deps.storage, &sender_addr)?;
    if sender_balance < amount {
        return Err(ContractError::insufficient_balance());
    }

    // 更新余额
    BALANCES.update(deps.storage, &sender_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() - amount)
    })?;

    BALANCES.update(deps.storage, &recipient_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() + amount)
    })?;

    // 更新交易模式
    update_transaction_pattern(deps.storage, &sender_addr, amount, &recipient_addr, env.block.time.seconds())?;

    // 分发推荐奖励
    let mut response = Response::new()
        .add_attribute("action", "transfer")
        .add_attribute("from", sender_addr)
        .add_attribute("to", recipient)
        .add_attribute("amount", amount);

    // 为接收者分发推荐奖励
    let referral_response = distribute_referral_rewards(deps, env, &recipient_addr, amount)?;
    response = response.add_attributes(referral_response.attributes);

    Ok(response)
}

pub fn execute_transfer_from(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    owner: String,
    recipient: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    let owner_addr = deps.api.addr_validate(&owner)?;
    let recipient_addr = deps.api.addr_validate(&recipient)?;
    let spender_addr = info.sender.clone();

    // 检查授权
    let allowance = ALLOWANCES.load(deps.storage, (&owner_addr, &spender_addr))?;
    if allowance.allowance < amount {
        return Err(ContractError::insufficient_allowance());
    }

    // 检查过期
    if allowance.expires.is_expired(&env.block) {
        return Err(ContractError::allowance_expired());
    }

    // 检查所有者余额
    let owner_balance = BALANCES.load(deps.storage, &owner_addr)?;
    if owner_balance < amount {
        return Err(ContractError::insufficient_balance());
    }

    // 更新余额
    BALANCES.update(deps.storage, &owner_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() - amount)
    })?;

    BALANCES.update(deps.storage, &recipient_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() + amount)
    })?;

    // 更新授权
    ALLOWANCES.update(deps.storage, (&owner_addr, &spender_addr), |allowance| -> Result<_, ContractError> {
        let mut allowance = allowance.unwrap();
        allowance.allowance -= amount;
        Ok(allowance)
    })?;

    Ok(Response::new()
        .add_attribute("action", "transfer_from")
        .add_attribute("from", owner)
        .add_attribute("to", recipient)
        .add_attribute("amount", amount))
}

pub fn execute_send(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    contract: String,
    amount: Uint128,
    msg: Binary,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    let contract_addr = deps.api.addr_validate(&contract)?;
    let sender_addr = info.sender.clone();

    // 检查发送者余额
    let sender_balance = BALANCES.load(deps.storage, &sender_addr)?;
    if sender_balance < amount {
        return Err(ContractError::insufficient_balance());
    }

    // 更新余额
    BALANCES.update(deps.storage, &sender_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() - amount)
    })?;

    // 创建接收消息
    let receive_msg = Cw20ReceiveMsg {
        sender: sender_addr.to_string(),
        amount,
        msg,
    };

    let wasm_msg = WasmMsg::Execute {
        contract_addr: contract_addr.to_string(),
        msg: to_json_binary(&receive_msg)?,
        funds: vec![],
    };

    Ok(Response::new()
        .add_message(wasm_msg)
        .add_attribute("action", "send")
        .add_attribute("from", sender_addr)
        .add_attribute("to", contract)
        .add_attribute("amount", amount))
}

pub fn execute_send_from(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    owner: String,
    contract: String,
    amount: Uint128,
    msg: Binary,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    let owner_addr = deps.api.addr_validate(&owner)?;
    let contract_addr = deps.api.addr_validate(&contract)?;
    let spender_addr = info.sender.clone();

    // 检查授权
    let allowance = ALLOWANCES.load(deps.storage, (&owner_addr, &spender_addr))?;
    if allowance.allowance < amount {
        return Err(ContractError::insufficient_allowance());
    }

    // 检查过期
    if allowance.expires.is_expired(&env.block) {
        return Err(ContractError::allowance_expired());
    }

    // 检查所有者余额
    let owner_balance = BALANCES.load(deps.storage, &owner_addr)?;
    if owner_balance < amount {
        return Err(ContractError::insufficient_balance());
    }

    // 更新余额
    BALANCES.update(deps.storage, &owner_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() - amount)
    })?;

    // 更新授权
    ALLOWANCES.update(deps.storage, (&owner_addr, &spender_addr), |allowance| -> Result<_, ContractError> {
        let mut allowance = allowance.unwrap();
        allowance.allowance -= amount;
        Ok(allowance)
    })?;

    // 创建接收消息
    let receive_msg = Cw20ReceiveMsg {
        sender: owner_addr.to_string(),
        amount,
        msg,
    };

    let wasm_msg = WasmMsg::Execute {
        contract_addr: contract_addr.to_string(),
        msg: to_json_binary(&receive_msg)?,
        funds: vec![],
    };

    Ok(Response::new()
        .add_message(wasm_msg)
        .add_attribute("action", "send_from")
        .add_attribute("from", owner)
        .add_attribute("to", contract)
        .add_attribute("amount", amount))
}

pub fn execute_burn(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    amount: Uint128,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    let sender_addr = info.sender.clone();

    // 检查余额
    let sender_balance = BALANCES.load(deps.storage, &sender_addr)?;
    if sender_balance < amount {
        return Err(ContractError::insufficient_balance());
    }

    // 更新余额
    BALANCES.update(deps.storage, &sender_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() - amount)
    })?;

    // 更新总供应量
    TOKEN_INFO.update(deps.storage, |mut info| -> Result<_, ContractError> {
        info.total_supply -= amount;
        Ok(info)
    })?;

    Ok(Response::new()
        .add_attribute("action", "burn")
        .add_attribute("amount", amount)
        .add_attribute("burner", sender_addr))
}

pub fn execute_burn_from(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    owner: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    let owner_addr = deps.api.addr_validate(&owner)?;
    let spender_addr = info.sender.clone();

    // 检查授权
    let allowance = ALLOWANCES.load(deps.storage, (&owner_addr, &spender_addr))?;
    if allowance.allowance < amount {
        return Err(ContractError::insufficient_allowance());
    }

    // 检查过期
    if allowance.expires.is_expired(&env.block) {
        return Err(ContractError::allowance_expired());
    }

    // 检查所有者余额
    let owner_balance = BALANCES.load(deps.storage, &owner_addr)?;
    if owner_balance < amount {
        return Err(ContractError::insufficient_balance());
    }

    // 更新余额
    BALANCES.update(deps.storage, &owner_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() - amount)
    })?;

    // 更新授权
    ALLOWANCES.update(deps.storage, (&owner_addr, &spender_addr), |allowance| -> Result<_, ContractError> {
        let mut allowance = allowance.unwrap();
        allowance.allowance -= amount;
        Ok(allowance)
    })?;

    // 更新总供应量
    TOKEN_INFO.update(deps.storage, |mut info| -> Result<_, ContractError> {
        info.total_supply -= amount;
        Ok(info)
    })?;

    Ok(Response::new()
        .add_attribute("action", "burn_from")
        .add_attribute("from", owner)
        .add_attribute("amount", amount)
        .add_attribute("burner", spender_addr))
}

pub fn execute_mint(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    recipient: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    // 验证铸造者权限
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.minter {
        return Err(ContractError::only_minter_can_mint());
    }

    // 验证供应量限制
    let current_supply = TOKEN_INFO.load(deps.storage)?.total_supply;
    if current_supply + amount > config.max_supply {
        return Err(ContractError::exceeds_max_supply());
    }

    let recipient_addr = deps.api.addr_validate(&recipient)?;

    // 更新余额
    BALANCES.update(deps.storage, &recipient_addr, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() + amount)
    })?;

    // 更新总供应量
    TOKEN_INFO.update(deps.storage, |mut info| -> Result<_, ContractError> {
        info.total_supply += amount;
        Ok(info)
    })?;

    Ok(Response::new()
        .add_attribute("action", "mint")
        .add_attribute("recipient", recipient)
        .add_attribute("amount", amount))
}

pub fn execute_increase_allowance(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    spender: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    let spender_addr = deps.api.addr_validate(&spender)?;
    let owner_addr = info.sender.clone();

    ALLOWANCES.update(deps.storage, (&owner_addr, &spender_addr), |allowance| -> Result<_, ContractError> {
        let mut allowance = allowance.unwrap_or(crate::state::AllowanceInfo {
            allowance: Uint128::zero(),
            expires: crate::state::Expiration::Never {},
        });
        allowance.allowance += amount;
        Ok(allowance)
    })?;

    Ok(Response::new()
        .add_attribute("action", "increase_allowance")
        .add_attribute("owner", owner_addr)
        .add_attribute("spender", spender)
        .add_attribute("amount", amount))
}

pub fn execute_decrease_allowance(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    spender: String,
    amount: Uint128,
) -> Result<Response, ContractError> {
    if amount.is_zero() {
        return Err(ContractError::invalid_amount());
    }

    let spender_addr = deps.api.addr_validate(&spender)?;
    let owner_addr = info.sender.clone();

    ALLOWANCES.update(deps.storage, (&owner_addr, &spender_addr), |allowance| -> Result<_, ContractError> {
        let mut allowance = allowance.unwrap_or(crate::state::AllowanceInfo {
            allowance: Uint128::zero(),
            expires: crate::state::Expiration::Never {},
        });
        if allowance.allowance < amount {
            allowance.allowance = Uint128::zero();
        } else {
            allowance.allowance -= amount;
        }
        Ok(allowance)
    })?;

    Ok(Response::new()
        .add_attribute("action", "decrease_allowance")
        .add_attribute("owner", owner_addr)
        .add_attribute("spender", spender)
        .add_attribute("amount", amount))
}

pub fn execute_set_nft_contract(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    contract: String,
) -> Result<Response, ContractError> {
    // 验证所有者权限
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.owner {
        return Err(ContractError::only_owner_can_update());
    }

    let contract_addr = deps.api.addr_validate(&contract)?;

    // 更新配置
    CONFIG.update(deps.storage, |mut config| -> Result<_, ContractError> {
        config.nft_contract = Some(contract_addr);
        Ok(config)
    })?;

    Ok(Response::new()
        .add_attribute("action", "set_nft_contract")
        .add_attribute("contract", contract))
}

pub fn execute_exchange_nft(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    token_ids: Vec<u64>,
) -> Result<Response, ContractError> {
    if token_ids.is_empty() {
        return Err(ContractError::invalid_amount());
    }

    if token_ids.len() > 100 {
        return Err(ContractError::batch_size_too_large());
    }

    // 检查 NFT 合约地址
    let config = CONFIG.load(deps.storage)?;
    let nft_contract = config.nft_contract.ok_or_else(|| ContractError::invalid_nft_contract())?;

    // 查询 NFT 信息并计算兑换数量
    let total_amount = crate::nft_integration::calculate_exchange_amount(
        deps.as_ref(),
        &nft_contract,
        &token_ids,
        &info.sender,
    )?;

    // 验证供应量限制
    let current_supply = TOKEN_INFO.load(deps.storage)?.total_supply;
    if current_supply + total_amount > config.max_supply {
        return Err(ContractError::exceeds_max_supply());
    }

    // 执行 NFT 销毁和 FT 铸造
    crate::nft_integration::burn_nfts(deps.as_ref(), &nft_contract, &token_ids, &info.sender)?;
    
    // 铸造 FT
    BALANCES.update(deps.storage, &info.sender, |balance| -> Result<_, ContractError> {
        Ok(balance.unwrap_or_default() + total_amount)
    })?;

    TOKEN_INFO.update(deps.storage, |mut info| -> Result<_, ContractError> {
        info.total_supply += total_amount;
        Ok(info)
    })?;

    Ok(Response::new()
        .add_attribute("action", "exchange_nft")
        .add_attribute("amount", total_amount)
        .add_attribute("token_count", token_ids.len().to_string())
        .add_attribute("exchanger", info.sender))
}

pub fn execute_batch_exchange_nft(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    exchanges: Vec<NftExchange>,
) -> Result<Response, ContractError> {
    if exchanges.is_empty() {
        return Err(ContractError::invalid_batch_exchange());
    }

    if exchanges.len() > 10 {
        return Err(ContractError::batch_size_too_large());
    }

    let mut total_amount = Uint128::zero();
    let mut total_tokens = 0;

    for exchange in &exchanges {
        if exchange.token_ids.is_empty() {
            return Err(ContractError::invalid_batch_exchange());
        }

        let recipient = exchange.recipient.as_ref().map(|s| s.as_str()).unwrap_or_else(|| info.sender.as_str());
        let recipient_addr = deps.api.addr_validate(recipient)?;

        // 计算兑换数量
        let config = CONFIG.load(deps.storage)?;
        let nft_contract = config.nft_contract.ok_or_else(|| ContractError::invalid_nft_contract())?;

        let amount = crate::nft_integration::calculate_exchange_amount(
            deps.as_ref(),
            &nft_contract,
            &exchange.token_ids,
            &recipient_addr,
        )?;

        total_amount += amount;
        total_tokens += exchange.token_ids.len();
    }

    // 验证供应量限制
    let config = CONFIG.load(deps.storage)?;
    let current_supply = TOKEN_INFO.load(deps.storage)?.total_supply;
    if current_supply + total_amount > config.max_supply {
        return Err(ContractError::exceeds_max_supply());
    }

    // 执行批量兑换
    for exchange in &exchanges {
        let recipient = exchange.recipient.as_ref().map(|s| s.as_str()).unwrap_or_else(|| info.sender.as_str());
        let recipient_addr = deps.api.addr_validate(recipient)?;

        let config = CONFIG.load(deps.storage)?;
        let nft_contract = config.nft_contract.ok_or_else(|| ContractError::invalid_nft_contract())?;

        let amount = crate::nft_integration::calculate_exchange_amount(
            deps.as_ref(),
            &nft_contract,
            &exchange.token_ids,
            &recipient_addr,
        )?;

        // 销毁 NFT
        crate::nft_integration::burn_nfts(deps.as_ref(), &nft_contract, &exchange.token_ids, &recipient_addr)?;

        // 铸造 FT
        BALANCES.update(deps.storage, &recipient_addr, |balance| -> Result<_, ContractError> {
            Ok(balance.unwrap_or_default() + amount)
        })?;
    }

    // 更新总供应量
    TOKEN_INFO.update(deps.storage, |mut info| -> Result<_, ContractError> {
        info.total_supply += total_amount;
        Ok(info)
    })?;

    Ok(Response::new()
        .add_attribute("action", "batch_exchange_nft")
        .add_attribute("total_amount", total_amount)
        .add_attribute("total_tokens", total_tokens.to_string())
        .add_attribute("exchange_count", exchanges.len().to_string()))
}

pub fn execute_update_minter(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    minter: String,
) -> Result<Response, ContractError> {
    // 验证所有者权限
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.owner {
        return Err(ContractError::only_owner_can_update());
    }

    let minter_addr = deps.api.addr_validate(&minter)?;

    // 更新配置
    CONFIG.update(deps.storage, |mut config| -> Result<_, ContractError> {
        config.minter = minter_addr.clone();
        Ok(config)
    })?;

    // 更新代币信息
    TOKEN_INFO.update(deps.storage, |mut info| -> Result<_, ContractError> {
        if let Some(ref mut mint) = info.mint {
            mint.minter = minter_addr;
        }
        Ok(info)
    })?;

    Ok(Response::new()
        .add_attribute("action", "update_minter")
        .add_attribute("minter", minter))
}

pub fn execute_update_owner(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    owner: String,
) -> Result<Response, ContractError> {
    // 验证所有者权限
    let config = CONFIG.load(deps.storage)?;
    if info.sender != config.owner {
        return Err(ContractError::only_owner_can_update());
    }

    let owner_addr = deps.api.addr_validate(&owner)?;

    // 更新配置
    CONFIG.update(deps.storage, |mut config| -> Result<_, ContractError> {
        config.owner = owner_addr;
        Ok(config)
    })?;

    Ok(Response::new()
        .add_attribute("action", "update_owner")
        .add_attribute("owner", owner))
}

pub fn execute_update_referral_config(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    config: crate::referral::ReferralConfig,
) -> Result<Response, ContractError> {
    // 验证所有者权限
    let contract_config = CONFIG.load(deps.storage)?;
    if info.sender != contract_config.owner {
        return Err(ContractError::only_owner_can_update());
    }

    // 保存推荐配置
    crate::referral::REFERRAL_CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("action", "update_referral_config")
        .add_attribute("enabled", config.enabled.to_string())
        .add_attribute("referrer_rate", config.referrer_base_rate.to_string())
        .add_attribute("referee_rate", config.referee_bonus_rate.to_string()))
}

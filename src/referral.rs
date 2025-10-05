use cosmwasm_std::{
    Deps, DepsMut, Env, MessageInfo, Response, Uint128, Addr, Decimal, StdResult, Order,
    Storage,
};
use cw_storage_plus::{Item, Map};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::error::ContractError;
use crate::state::{BALANCES};

// 推荐配置
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralConfig {
    pub enabled: bool,
    pub referrer_base_rate: Decimal,     // 5% (0.05)
    pub referee_bonus_rate: Decimal,     // 2% (0.02)
    pub max_referral_depth: u8,         // 3 级
    pub level_2_rate: Decimal,          // 2% (0.02)
    pub level_3_rate: Decimal,          // 1% (0.01)
    pub min_transaction_amount: Uint128, // 100 LUCKEE
    pub min_cumulative_amount: Uint128,  // 500 LUCKEE
    pub max_referrals_per_day: u32,     // 5 个/天
    pub max_referrals_per_user: u32,    // 100 个/用户
    pub referrer_cooldown: u64,         // 3600 秒 (1小时)
    pub referee_cooldown: u64,          // 86400 秒 (24小时)
    pub min_referrer_balance: Uint128,  // 1000 LUCKEE
    pub min_account_age: u64,           // 604800 秒 (7天)
    pub min_transaction_count: u32,     // 3 次
    pub min_unique_recipients: u32,    // 2 个
}

// 推荐人等级
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReferrerLevel {
    Bronze,   // 青铜: 1.0x
    Silver,   // 白银: 1.2x
    Gold,     // 黄金: 1.5x
    Platinum, // 铂金: 2.0x
}

impl ReferrerLevel {
    pub fn from_referral_count(count: u32) -> Self {
        match count {
            0..=9 => ReferrerLevel::Bronze,
            10..=49 => ReferrerLevel::Silver,
            50..=99 => ReferrerLevel::Gold,
            _ => ReferrerLevel::Platinum,
        }
    }

    pub fn multiplier(&self) -> Decimal {
        match self {
            ReferrerLevel::Bronze => Decimal::from_str("1.0").unwrap(),
            ReferrerLevel::Silver => Decimal::from_str("1.2").unwrap(),
            ReferrerLevel::Gold => Decimal::from_str("1.5").unwrap(),
            ReferrerLevel::Platinum => Decimal::from_str("2.0").unwrap(),
        }
    }
}

// 推荐统计
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralStats {
    pub total_referrals: u32,
    pub active_referrals: u32,
    pub total_rewards_earned: Uint128,
    pub level_1_referrals: u32,
    pub level_2_referrals: u32,
    pub level_3_referrals: u32,
    pub referrals_this_month: u32,
    pub referrals_last_month: u32,
    pub last_referral_time: u64,
    pub current_level: ReferrerLevel,
    pub level_progress: u32,
}

// 交易行为模式
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct TransactionPattern {
    pub total_transactions: u32,
    pub total_volume: Uint128,
    pub avg_transaction_size: Uint128,
    pub first_transaction_time: u64,
    pub last_transaction_time: u64,
    pub unique_recipients: u32,
    pub unique_senders: u32,
}

// 推荐关系
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralRelation {
    pub referrer: Addr,
    pub referee: Addr,
    pub created_at: u64,
    pub first_transaction_time: Option<u64>,
    pub total_transaction_amount: Uint128,
    pub rewards_distributed: Uint128,
    pub active: bool,
}

// 存储定义
pub const REFERRAL_CONFIG: Item<ReferralConfig> = Item::new("referral_config");
pub const REFERRAL_RELATIONS: Map<&Addr, ReferralRelation> = Map::new("referral_relations");
pub const REFERRAL_STATS: Map<&Addr, ReferralStats> = Map::new("referral_stats");
pub const TRANSACTION_PATTERNS: Map<&Addr, TransactionPattern> = Map::new("transaction_patterns");
pub const REFERRAL_COOLDOWN: Map<&Addr, u64> = Map::new("referral_cooldown");
pub const REFERRAL_DAILY_COUNT: Map<(&Addr, u64), u32> = Map::new("referral_daily_count");
pub const CUMULATIVE_TRANSACTIONS: Map<&Addr, Uint128> = Map::new("cumulative_transactions");

// 响应类型
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralConfigResponse {
    pub config: ReferralConfig,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralStatsResponse {
    pub address: String,
    pub stats: ReferralStats,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralRelationResponse {
    pub address: String,
    pub relation: Option<ReferralRelation>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralLeaderboardEntry {
    pub address: String,
    pub total_referrals: u32,
    pub total_rewards: Uint128,
    pub level: ReferrerLevel,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralLeaderboardResponse {
    pub leaderboard: Vec<ReferralLeaderboardEntry>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ReferralEligibilityResponse {
    pub referrer_eligible: bool,
    pub referee_eligible: bool,
    pub reasons: Vec<String>,
}

// 初始化推荐配置
pub fn initialize_referral_config(storage: &mut dyn Storage) -> Result<(), cosmwasm_std::StdError> {
    let config = ReferralConfig {
        enabled: true,
        referrer_base_rate: Decimal::from_str("0.05").unwrap(), // 5%
        referee_bonus_rate: Decimal::from_str("0.02").unwrap(),  // 2%
        max_referral_depth: 3,
        level_2_rate: Decimal::from_str("0.02").unwrap(),       // 2%
        level_3_rate: Decimal::from_str("0.01").unwrap(),       // 1%
        min_transaction_amount: Uint128::new(100_000_000),      // 100 LUCKEE
        min_cumulative_amount: Uint128::new(500_000_000),       // 500 LUCKEE
        max_referrals_per_day: 5,
        max_referrals_per_user: 100,
        referrer_cooldown: 3600,                               // 1小时
        referee_cooldown: 86400,                               // 24小时
        min_referrer_balance: Uint128::new(1_000_000_000),     // 1000 LUCKEE
        min_account_age: 604800,                               // 7天
        min_transaction_count: 3,
        min_unique_recipients: 2,
    };
    
    REFERRAL_CONFIG.save(storage, &config)
}

// 设置推荐人
pub fn execute_set_referrer(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    referrer: String,
) -> Result<Response, ContractError> {
    let config = REFERRAL_CONFIG.load(deps.storage)?;
    if !config.enabled {
        return Err(ContractError::referral_system_disabled());
    }

    let referrer_addr = deps.api.addr_validate(&referrer)?;
    let referee_addr = info.sender;

    // 验证推荐请求
    validate_referral_request(deps.as_ref(), &referrer_addr, &referee_addr)?;

    // 检查冷却时间
    check_referral_cooldown(deps.as_ref(), &referrer_addr, env.block.time.seconds())?;
    check_referee_cooldown(deps.as_ref(), &referee_addr, env.block.time.seconds())?;

    // 检查每日推荐限制
    check_daily_referral_limit(deps.as_ref(), &referrer_addr, env.block.time.seconds())?;

    // 创建推荐关系
    let relation = ReferralRelation {
        referrer: referrer_addr.clone(),
        referee: referee_addr.clone(),
        created_at: env.block.time.seconds(),
        first_transaction_time: None,
        total_transaction_amount: Uint128::zero(),
        rewards_distributed: Uint128::zero(),
        active: true,
    };

    REFERRAL_RELATIONS.save(deps.storage, &referee_addr, &relation)?;

    // 更新推荐统计
    update_referral_stats(deps.storage, &referrer_addr, 1)?;

    // 设置冷却时间
    REFERRAL_COOLDOWN.save(deps.storage, &referrer_addr, &env.block.time.seconds())?;
    REFERRAL_COOLDOWN.save(deps.storage, &referee_addr, &env.block.time.seconds())?;

    // 更新每日推荐计数
    let day_key = (env.block.time.seconds() / 86400) as u64;
    REFERRAL_DAILY_COUNT.update(deps.storage, (&referrer_addr, day_key), |count| -> Result<_, ContractError> {
        Ok(count.unwrap_or(0) + 1)
    })?;

    Ok(Response::new()
        .add_attribute("action", "referral_established")
        .add_attribute("referrer", referrer_addr)
        .add_attribute("referee", referee_addr)
        .add_attribute("timestamp", env.block.time.seconds().to_string()))
}

// 验证推荐请求
pub fn validate_referral_request(
    deps: Deps,
    referrer: &Addr,
    referee: &Addr,
) -> Result<(), ContractError> {
    // 1. 防止自推荐
    if referrer == referee {
        return Err(ContractError::self_referral());
    }

    // 2. 检查是否已被推荐
    if REFERRAL_RELATIONS.has(deps.storage, referee) {
        return Err(ContractError::already_referred());
    }

    // 3. 验证推荐人资格
    validate_referrer_eligibility(deps, referrer)?;

    // 4. 验证被推荐人资格
    validate_referee_eligibility(deps, referee)?;

    // 5. 检查推荐链深度
    validate_referral_chain(deps, referrer, referee)?;

    Ok(())
}

// 验证推荐人资格
pub fn validate_referrer_eligibility(
    deps: Deps,
    referrer: &Addr,
) -> Result<(), ContractError> {
    let config = REFERRAL_CONFIG.load(deps.storage)?;

    // 检查余额
    let balance = BALANCES.load(deps.storage, referrer)?;
    if balance < config.min_referrer_balance {
        return Err(ContractError::insufficient_balance_for_referral());
    }

    // 检查交易模式
    if let Ok(pattern) = TRANSACTION_PATTERNS.load(deps.storage, referrer) {
        if pattern.total_transactions < config.min_transaction_count {
            return Err(ContractError::insufficient_transaction_history());
        }
        if pattern.unique_recipients < config.min_unique_recipients {
            return Err(ContractError::suspicious_pattern());
        }
    } else {
        return Err(ContractError::no_transaction_history());
    }

    // 检查推荐数量限制
    let stats = REFERRAL_STATS.load(deps.storage, referrer)?;
    if stats.total_referrals >= config.max_referrals_per_user {
        return Err(ContractError::max_referrals_exceeded());
    }

    Ok(())
}

// 验证被推荐人资格
pub fn validate_referee_eligibility(
    deps: Deps,
    referee: &Addr,
) -> Result<(), ContractError> {
    // 检查是否已有推荐关系
    if REFERRAL_RELATIONS.has(deps.storage, referee) {
        return Err(ContractError::already_referred());
    }

    // 检查交易历史（新用户应该交易较少）
    if let Ok(pattern) = TRANSACTION_PATTERNS.load(deps.storage, referee) {
        if pattern.total_transactions >= 5 {
            return Err(ContractError::too_many_transactions());
        }
    }

    Ok(())
}

// 检查推荐链深度
pub fn validate_referral_chain(
    deps: Deps,
    referrer: &Addr,
    referee: &Addr,
) -> Result<(), ContractError> {
    let mut current = referrer.clone();
    let mut depth = 0;
    let max_depth = 10; // 防止无限循环

    while let Ok(relation) = REFERRAL_RELATIONS.load(deps.storage, &current) {
        if relation.referrer == *referee {
            return Err(ContractError::circular_referral());
        }
        current = relation.referrer;
        depth += 1;

        if depth > max_depth {
            break;
        }
    }

    Ok(())
}

// 检查推荐人冷却时间
pub fn check_referral_cooldown(
    deps: Deps,
    referrer: &Addr,
    current_time: u64,
) -> Result<(), ContractError> {
    let config = REFERRAL_CONFIG.load(deps.storage)?;
    
    if let Ok(last_referral_time) = REFERRAL_COOLDOWN.load(deps.storage, referrer) {
        if current_time - last_referral_time < config.referrer_cooldown {
            return Err(ContractError::referral_cooldown());
        }
    }
    
    Ok(())
}

// 检查被推荐人冷却时间
pub fn check_referee_cooldown(
    deps: Deps,
    referee: &Addr,
    current_time: u64,
) -> Result<(), ContractError> {
    let config = REFERRAL_CONFIG.load(deps.storage)?;
    
    if let Ok(last_set_time) = REFERRAL_COOLDOWN.load(deps.storage, referee) {
        if current_time - last_set_time < config.referee_cooldown {
            return Err(ContractError::referee_cooldown());
        }
    }
    
    Ok(())
}

// 检查每日推荐限制
pub fn check_daily_referral_limit(
    deps: Deps,
    referrer: &Addr,
    current_time: u64,
) -> Result<(), ContractError> {
    let config = REFERRAL_CONFIG.load(deps.storage)?;
    let day_key = (current_time / 86400) as u64;
    
    let daily_count = REFERRAL_DAILY_COUNT.load(deps.storage, (&referrer, day_key)).unwrap_or(0);
    if daily_count >= config.max_referrals_per_day {
        return Err(ContractError::daily_referral_limit_exceeded());
    }
    
    Ok(())
}

// 更新推荐统计
pub fn update_referral_stats(
    storage: &mut dyn Storage,
    referrer: &Addr,
    new_referrals: u32,
) -> Result<(), ContractError> {
    let mut stats = REFERRAL_STATS.load(storage, referrer).unwrap_or(ReferralStats {
        total_referrals: 0,
        active_referrals: 0,
        total_rewards_earned: Uint128::zero(),
        level_1_referrals: 0,
        level_2_referrals: 0,
        level_3_referrals: 0,
        referrals_this_month: 0,
        referrals_last_month: 0,
        last_referral_time: 0,
        current_level: ReferrerLevel::Bronze,
        level_progress: 0,
    });

    stats.total_referrals += new_referrals;
    stats.active_referrals += new_referrals;
    stats.level_1_referrals += new_referrals;
    stats.current_level = ReferrerLevel::from_referral_count(stats.total_referrals);
    stats.level_progress = stats.total_referrals % 10; // 当前等级进度

    REFERRAL_STATS.save(storage, referrer, &stats)?;
    Ok(())
}

// 分发推荐奖励
pub fn distribute_referral_rewards(
    deps: DepsMut,
    env: Env,
    referee: &Addr,
    transaction_amount: Uint128,
) -> Result<Response, ContractError> {
    let config = REFERRAL_CONFIG.load(deps.storage)?;
    if !config.enabled {
        return Ok(Response::new());
    }

    // 检查最小交易金额
    if transaction_amount < config.min_transaction_amount {
        return Ok(Response::new());
    }

    // 更新累计交易金额
    let cumulative_amount = CUMULATIVE_TRANSACTIONS.update(deps.storage, referee, |amount| -> Result<_, ContractError> {
        Ok(amount.unwrap_or_default() + transaction_amount)
    })?;

    // 检查是否达到累计门槛
    if cumulative_amount < config.min_cumulative_amount {
        return Ok(Response::new());
    }

    let mut response = Response::new();
    let mut total_rewards = Uint128::zero();

    // 获取推荐关系
    if let Ok(relation) = REFERRAL_RELATIONS.load(deps.storage, referee) {
        if !relation.active {
            return Ok(response);
        }

        // 更新推荐关系
        let mut updated_relation = relation.clone();
        if updated_relation.first_transaction_time.is_none() {
            updated_relation.first_transaction_time = Some(env.block.time.seconds());
        }
        updated_relation.total_transaction_amount += transaction_amount;

        // 分发多级推荐奖励
        let mut current_referee = referee.clone();
        for level in 1..=config.max_referral_depth {
            if let Ok(relation) = REFERRAL_RELATIONS.load(deps.storage, &current_referee) {
                let referrer = relation.referrer;
                
                // 计算奖励
                let base_rate = match level {
                    1 => config.referrer_base_rate,
                    2 => config.level_2_rate,
                    3 => config.level_3_rate,
                    _ => Decimal::zero(),
                };

                let base_reward = transaction_amount.multiply_ratio(
                    base_rate.atomics(),
                    Uint128::from(10_u128.pow(base_rate.decimal_places()))
                );
                
                // 应用等级倍数
                let stats = REFERRAL_STATS.load(deps.storage, &referrer)?;
                let level_multiplier = stats.current_level.multiplier();
                let final_reward = base_reward.multiply_ratio(
                    level_multiplier.atomics(),
                    Uint128::from(10_u128.pow(level_multiplier.decimal_places()))
                );

                if !final_reward.is_zero() {
                    // 分发奖励
                    BALANCES.update(deps.storage, &referrer, |balance| -> Result<_, ContractError> {
                        Ok(balance.unwrap_or_default() + final_reward)
                    })?;

                    // 更新推荐统计
                    REFERRAL_STATS.update(deps.storage, &referrer, |stats_opt| -> Result<_, ContractError> {
                        let mut stats = stats_opt.unwrap_or(ReferralStats {
                            total_referrals: 0,
                            active_referrals: 0,
                            total_rewards_earned: Uint128::zero(),
                            level_1_referrals: 0,
                            level_2_referrals: 0,
                            level_3_referrals: 0,
                            referrals_this_month: 0,
                            referrals_last_month: 0,
                            last_referral_time: 0,
                            current_level: ReferrerLevel::Bronze,
                            level_progress: 0,
                        });
                        stats.total_rewards_earned += final_reward;
                        match level {
                            1 => stats.level_1_referrals += 1,
                            2 => stats.level_2_referrals += 1,
                            3 => stats.level_3_referrals += 1,
                            _ => {}
                        }
                        Ok(stats)
                    })?;

                    // 更新推荐关系
                    updated_relation.rewards_distributed += final_reward;
                    total_rewards += final_reward;

                    // 添加事件属性
                    response = response
                        .add_attribute(&format!("level_{}_referrer", level), referrer.to_string())
                        .add_attribute(&format!("level_{}_reward", level), final_reward)
                        .add_attribute(&format!("level_{}_multiplier", level), level_multiplier.to_string());
                }

                current_referee = referrer;
            } else {
                break;
            }
        }

        // 保存更新的推荐关系
        REFERRAL_RELATIONS.save(deps.storage, referee, &updated_relation)?;
    }

    // 分发被推荐人奖励
    let referee_bonus = transaction_amount.multiply_ratio(
        config.referee_bonus_rate.atomics(),
        Uint128::from(10_u128.pow(config.referee_bonus_rate.decimal_places()))
    );
    if !referee_bonus.is_zero() {
        BALANCES.update(deps.storage, referee, |balance| -> Result<_, ContractError> {
            Ok(balance.unwrap_or_default() + referee_bonus)
        })?;

        total_rewards += referee_bonus;
        response = response
            .add_attribute("referee_bonus", referee_bonus)
            .add_attribute("referee", referee.to_string());
    }

    Ok(response
        .add_attribute("action", "referral_reward_distributed")
        .add_attribute("total_rewards", total_rewards)
        .add_attribute("transaction_amount", transaction_amount))
}

// 更新交易模式
pub fn update_transaction_pattern(
    storage: &mut dyn Storage,
    addr: &Addr,
    amount: Uint128,
    _recipient: &Addr,
    current_time: u64,
) -> Result<(), ContractError> {
    let mut pattern = TRANSACTION_PATTERNS.load(storage, addr).unwrap_or(TransactionPattern {
        total_transactions: 0,
        total_volume: Uint128::zero(),
        avg_transaction_size: Uint128::zero(),
        first_transaction_time: current_time,
        last_transaction_time: current_time,
        unique_recipients: 0,
        unique_senders: 0,
    });

    pattern.total_transactions += 1;
    pattern.total_volume += amount;
    pattern.avg_transaction_size = pattern.total_volume / Uint128::from(pattern.total_transactions);
    pattern.last_transaction_time = current_time;

    // 这里简化处理，实际应该维护唯一地址集合
    pattern.unique_recipients += 1;

    TRANSACTION_PATTERNS.save(storage, addr, &pattern)?;
    Ok(())
}

// 查询函数
pub fn query_referral_config(deps: Deps) -> StdResult<ReferralConfigResponse> {
    let config = REFERRAL_CONFIG.load(deps.storage)?;
    Ok(ReferralConfigResponse { config })
}

pub fn query_referral_stats(deps: Deps, address: String) -> StdResult<ReferralStatsResponse> {
    let addr = deps.api.addr_validate(&address)?;
    let stats = REFERRAL_STATS.load(deps.storage, &addr)?;
    Ok(ReferralStatsResponse {
        address,
        stats,
    })
}

pub fn query_referral_relation(deps: Deps, address: String) -> StdResult<ReferralRelationResponse> {
    let addr = deps.api.addr_validate(&address)?;
    let relation = REFERRAL_RELATIONS.may_load(deps.storage, &addr)?;
    Ok(ReferralRelationResponse {
        address,
        relation,
    })
}

pub fn query_referral_leaderboard(
    deps: Deps,
    limit: Option<u32>,
) -> StdResult<ReferralLeaderboardResponse> {
    let limit = limit.unwrap_or(10).min(100) as usize;
    
    let leaderboard: StdResult<Vec<_>> = REFERRAL_STATS
        .range(deps.storage, None, None, Order::Descending)
        .take(limit)
        .map(|item| {
            let (addr, stats) = item?;
            Ok(ReferralLeaderboardEntry {
                address: addr.to_string(),
                total_referrals: stats.total_referrals,
                total_rewards: stats.total_rewards_earned,
                level: stats.current_level,
            })
        })
        .collect();
    
    Ok(ReferralLeaderboardResponse {
        leaderboard: leaderboard?,
    })
}

pub fn query_referral_eligibility(
    deps: Deps,
    referrer: String,
    referee: String,
) -> StdResult<ReferralEligibilityResponse> {
    let referrer_addr = deps.api.addr_validate(&referrer)?;
    let referee_addr = deps.api.addr_validate(&referee)?;
    
    let mut reasons = Vec::new();
    let mut referrer_eligible = true;
    let mut referee_eligible = true;

    // 检查推荐人资格
    match validate_referrer_eligibility(deps, &referrer_addr) {
        Ok(_) => {},
        Err(e) => {
            referrer_eligible = false;
            reasons.push(format!("Referrer not eligible: {}", e));
        }
    }

    // 检查被推荐人资格
    match validate_referee_eligibility(deps, &referee_addr) {
        Ok(_) => {},
        Err(e) => {
            referee_eligible = false;
            reasons.push(format!("Referee not eligible: {}", e));
        }
    }

    Ok(ReferralEligibilityResponse {
        referrer_eligible,
        referee_eligible,
        reasons,
    })
}

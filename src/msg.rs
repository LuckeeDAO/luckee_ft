use cosmwasm_std::{Uint128, Binary};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct InstantiateMsg {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub initial_supply: Uint128,
    pub minter: String,
    pub nft_contract: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    // 标准 CW20 接口
    Transfer { recipient: String, amount: Uint128 },
    TransferFrom { owner: String, recipient: String, amount: Uint128 },
    Send { contract: String, amount: Uint128, msg: Binary },
    SendFrom { owner: String, contract: String, amount: Uint128, msg: Binary },
    Burn { amount: Uint128 },
    BurnFrom { owner: String, amount: Uint128 },
    Mint { recipient: String, amount: Uint128 },
    IncreaseAllowance { spender: String, amount: Uint128 },
    DecreaseAllowance { spender: String, amount: Uint128 },
    
    // 扩展功能
    SetNftContract { contract: String },
    ExchangeNft { token_ids: Vec<u64> },
    BatchExchangeNft { exchanges: Vec<NftExchange> },
    
    // 管理员功能
    UpdateMinter { minter: String },
    UpdateOwner { owner: String },
    
    // 推荐功能
    SetReferrer { referrer: String },
    UpdateReferralConfig { config: crate::referral::ReferralConfig },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    // 标准 CW20 查询
    Balance { address: String },
    TokenInfo {},
    Minter {},
    Allowance { owner: String, spender: String },
    AllAllowances { owner: String, start_after: Option<String>, limit: Option<u32> },
    AllAccounts { start_after: Option<String>, limit: Option<u32> },
    
    // 扩展查询
    NftContract {},
    ExchangeRate { nft_kind: NftKind },
    AllExchangeRates {},
    Config {},
    
    // 推荐系统查询
    ReferralConfig {},
    ReferralStats { address: String },
    ReferralRelation { address: String },
    ReferralLeaderboard { limit: Option<u32> },
    ReferralEligibility { referrer: String, referee: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NftExchange {
    pub token_ids: Vec<u64>,
    pub recipient: Option<String>, // 如果为None，则使用调用者地址
}

// NFT 类型定义，与 luckee_nft 保持一致
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NftKind {
    Clover,      // 四叶草 - 0
    Firefly,     // 流萤 - 1
    Koi,         // 赤色锦鲤 - 2
    Lamp,        // 三愿神灯 - 3
    Spindle,     // 命运纺锤 - 4
    Sage,        // 悟道者 - 5
    Polaris,     // 紫薇帝星 - 6
    Roulette,    // 轮盘之主 - 7
    Genesis,     // 造化元灵 - 8
}

impl NftKind {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(NftKind::Clover),
            1 => Some(NftKind::Firefly),
            2 => Some(NftKind::Koi),
            3 => Some(NftKind::Lamp),
            4 => Some(NftKind::Spindle),
            5 => Some(NftKind::Sage),
            6 => Some(NftKind::Polaris),
            7 => Some(NftKind::Roulette),
            8 => Some(NftKind::Genesis),
            _ => None,
        }
    }

    pub fn to_u8(&self) -> u8 {
        match self {
            NftKind::Clover => 0,
            NftKind::Firefly => 1,
            NftKind::Koi => 2,
            NftKind::Lamp => 3,
            NftKind::Spindle => 4,
            NftKind::Sage => 5,
            NftKind::Polaris => 6,
            NftKind::Roulette => 7,
            NftKind::Genesis => 8,
        }
    }

    // 获取兑换比例
    pub fn exchange_rate(&self) -> Uint128 {
        match self {
            NftKind::Clover => Uint128::new(800000), // 0.8 FT (6位小数)
            NftKind::Firefly => Uint128::new(1000000), // 1 FT (6位小数)
            NftKind::Koi => Uint128::new(4000000), // 4 FT (6位小数)
            NftKind::Lamp => Uint128::new(20000000), // 20 FT (6位小数)
            NftKind::Spindle => Uint128::new(200000000), // 200 FT (6位小数)
            NftKind::Sage => Uint128::new(2000000000), // 2000 FT (6位小数)
            NftKind::Polaris => Uint128::new(20000000000), // 20000 FT (6位小数)
            NftKind::Roulette => Uint128::new(200000000000), // 200000 FT (6位小数)
            NftKind::Genesis => Uint128::new(2000000000000), // 2000000 FT (6位小数)
        }
    }
}

// 响应类型
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct BalanceResponse {
    pub balance: Uint128,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct TokenInfoResponse {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub total_supply: Uint128,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct MinterResponse {
    pub minter: Option<String>,
    pub cap: Option<Uint128>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AllowanceResponse {
    pub allowance: Uint128,
    pub expires: Option<crate::state::Expiration>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AllAllowancesResponse {
    pub allowances: Vec<crate::query::QueryAllowanceInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AllAccountsResponse {
    pub accounts: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NftContractResponse {
    pub contract: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ExchangeRateResponse {
    pub nft_kind: NftKind,
    pub rate: Uint128,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AllExchangeRatesResponse {
    pub rates: Vec<ExchangeRateResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ConfigResponse {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub total_supply: Uint128,
    pub max_supply: Uint128,
    pub owner: String,
    pub minter: String,
    pub nft_contract: Option<String>,
    pub blind_box_contract: String,
}

use cosmwasm_std::{Addr, Uint128, Storage};
use cw_storage_plus::{Item, Map};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::msg::NftKind;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AllowanceInfo {
    pub allowance: Uint128,
    pub expires: Expiration,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub enum Expiration {
    Never {},
    AtHeight(u64),
    AtTime(u64),
}

impl Expiration {
    pub fn is_expired(&self, block: &cosmwasm_std::BlockInfo) -> bool {
        match self {
            Expiration::Never {} => false,
            Expiration::AtHeight(height) => block.height >= *height,
            Expiration::AtTime(time) => block.time.seconds() >= *time,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Config {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub total_supply: Uint128,
    pub max_supply: Uint128,
    pub owner: Addr,
    pub minter: Addr,
    pub nft_contract: Option<Addr>,
    pub blind_box_contract: Addr,
}

pub const CONFIG: Item<Config> = Item::new("config");
pub const TOKEN_INFO: Item<crate::contract::TokenInfo> = Item::new("token_info");
pub const BALANCES: Map<&Addr, Uint128> = Map::new("balances");
pub const ALLOWANCES: Map<(&Addr, &Addr), AllowanceInfo> = Map::new("allowances");

// NFT 兑换相关存储
pub const NFT_EXCHANGE_RATES: Map<u8, Uint128> = Map::new("nft_exchange_rates");

pub fn initialize_exchange_rates(storage: &mut dyn Storage) -> Result<(), cosmwasm_std::StdError> {
    // 初始化 NFT 兑换比例（6位小数）
    let rates = vec![
        (0u8, Uint128::new(800000)),   // Clover (0.8 FT)
        (1u8, Uint128::new(1000000)),  // Firefly (1 FT)
        (2u8, Uint128::new(4000000)),  // Koi (4 FT)
        (3u8, Uint128::new(20000000)), // Lamp (20 FT)
        (4u8, Uint128::new(200000000)), // Spindle (200 FT)
        (5u8, Uint128::new(2000000000)), // Sage (2000 FT)
        (6u8, Uint128::new(20000000000)), // Polaris (20000 FT)
        (7u8, Uint128::new(200000000000)), // Roulette (200000 FT)
        (8u8, Uint128::new(2000000000000)), // Genesis (2000000 FT)
    ];

    for (kind, rate) in rates {
        NFT_EXCHANGE_RATES.save(storage, kind, &rate)?;
    }

    Ok(())
}

pub fn get_exchange_rate(storage: &dyn Storage, nft_kind: &NftKind) -> Result<Uint128, cosmwasm_std::StdError> {
    let kind_value = nft_kind.to_u8();
    NFT_EXCHANGE_RATES.load(storage, kind_value)
}

pub fn set_exchange_rate(
    storage: &mut dyn Storage,
    nft_kind: &NftKind,
    rate: Uint128,
) -> Result<(), cosmwasm_std::StdError> {
    let kind_value = nft_kind.to_u8();
    NFT_EXCHANGE_RATES.save(storage, kind_value, &rate)
}

pub fn get_all_exchange_rates(storage: &dyn Storage) -> Result<Vec<(u8, Uint128)>, cosmwasm_std::StdError> {
    NFT_EXCHANGE_RATES.range(storage, None, None, cosmwasm_std::Order::Ascending)
        .collect::<Result<Vec<_>, _>>()
}
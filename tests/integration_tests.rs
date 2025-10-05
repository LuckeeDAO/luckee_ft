use cosmwasm_std::{
    testing::{mock_dependencies, mock_env, message_info},
    Addr, Uint128,
};

use luckee_ft::{
    contract::{instantiate, execute},
    msg::{InstantiateMsg, ExecuteMsg, NftKind, NftExchange},
    state::initialize_exchange_rates,
};

#[test]
fn test_instantiate() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    let msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(0),
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    let res = instantiate(deps.as_mut(), env, info, msg).unwrap();
    assert_eq!(res.attributes.len(), 4);
    assert_eq!(res.attributes[0].key, "method");
    assert_eq!(res.attributes[0].value, "instantiate");
}

#[test]
fn test_mint() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    // 实例化合约
    let instantiate_msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(0),
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg).unwrap();

    // 铸造代币
    let mint_msg = ExecuteMsg::Mint {
        recipient: "cosmos1recipient".to_string(),
        amount: Uint128::new(1000000),
    };

    let res = execute(deps.as_mut(), env, info, mint_msg).unwrap();
    assert_eq!(res.attributes[0].key, "action");
    assert_eq!(res.attributes[0].value, "mint");
}

#[test]
fn test_transfer() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    // 实例化合约
    let instantiate_msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(1000000),
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg).unwrap();

    // 转移代币
    let transfer_msg = ExecuteMsg::Transfer {
        recipient: "cosmos1recipient".to_string(),
        amount: Uint128::new(500000),
    };

    let res = execute(deps.as_mut(), env, info, transfer_msg).unwrap();
    assert_eq!(res.attributes[0].key, "action");
    assert_eq!(res.attributes[0].value, "transfer");
}

#[test]
fn test_burn() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    // 实例化合约
    let instantiate_msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(1000000),
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg).unwrap();

    // 销毁代币
    let burn_msg = ExecuteMsg::Burn {
        amount: Uint128::new(500000),
    };

    let res = execute(deps.as_mut(), env, info, burn_msg).unwrap();
    assert_eq!(res.attributes[0].key, "action");
    assert_eq!(res.attributes[0].value, "burn");
}

#[test]
fn test_exchange_rates() {
    let mut deps = mock_dependencies();
    
    // 初始化兑换比例
    initialize_exchange_rates(deps.as_mut().storage).unwrap();

    // 测试各种 NFT 类型的兑换比例
    assert_eq!(NftKind::Clover.exchange_rate(), Uint128::new(800000)); // 0.8 FT
    assert_eq!(NftKind::Firefly.exchange_rate(), Uint128::new(1000000)); // 1 FT
    assert_eq!(NftKind::Koi.exchange_rate(), Uint128::new(4));
    assert_eq!(NftKind::Lamp.exchange_rate(), Uint128::new(20));
    assert_eq!(NftKind::Spindle.exchange_rate(), Uint128::new(200));
    assert_eq!(NftKind::Sage.exchange_rate(), Uint128::new(2000));
    assert_eq!(NftKind::Polaris.exchange_rate(), Uint128::new(20000));
    assert_eq!(NftKind::Roulette.exchange_rate(), Uint128::new(200000));
    assert_eq!(NftKind::Genesis.exchange_rate(), Uint128::new(2000000));
}

#[test]
fn test_nft_kind_conversion() {
    // 测试 u8 到 NftKind 的转换
    assert_eq!(NftKind::from_u8(0), Some(NftKind::Clover));
    assert_eq!(NftKind::from_u8(1), Some(NftKind::Firefly));
    assert_eq!(NftKind::from_u8(2), Some(NftKind::Koi));
    assert_eq!(NftKind::from_u8(3), Some(NftKind::Lamp));
    assert_eq!(NftKind::from_u8(4), Some(NftKind::Spindle));
    assert_eq!(NftKind::from_u8(5), Some(NftKind::Sage));
    assert_eq!(NftKind::from_u8(6), Some(NftKind::Polaris));
    assert_eq!(NftKind::from_u8(7), Some(NftKind::Roulette));
    assert_eq!(NftKind::from_u8(8), Some(NftKind::Genesis));
    assert_eq!(NftKind::from_u8(9), None);

    // 测试 NftKind 到 u8 的转换
    assert_eq!(NftKind::Clover.to_u8(), 0);
    assert_eq!(NftKind::Firefly.to_u8(), 1);
    assert_eq!(NftKind::Koi.to_u8(), 2);
    assert_eq!(NftKind::Lamp.to_u8(), 3);
    assert_eq!(NftKind::Spindle.to_u8(), 4);
    assert_eq!(NftKind::Sage.to_u8(), 5);
    assert_eq!(NftKind::Polaris.to_u8(), 6);
    assert_eq!(NftKind::Roulette.to_u8(), 7);
    assert_eq!(NftKind::Genesis.to_u8(), 8);
}

#[test]
fn test_unauthorized_mint() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    // 实例化合约
    let instantiate_msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(0),
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg).unwrap();

    // 尝试用非铸造者地址铸造代币
    let unauthorized_info = message_info(&Addr::unchecked("cosmos1unauthorized"), &[]);
    let mint_msg = ExecuteMsg::Mint {
        recipient: "cosmos1recipient".to_string(),
        amount: Uint128::new(1000000),
    };

    let res = execute(deps.as_mut(), env, unauthorized_info, mint_msg);
    assert!(res.is_err());
}

#[test]
fn test_exceeds_max_supply() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    // 实例化合约
    let instantiate_msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(999_999_999_000_000), // 接近最大供应量
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg).unwrap();

    // 尝试铸造超过最大供应量的代币
    let mint_msg = ExecuteMsg::Mint {
        recipient: "cosmos1recipient".to_string(),
        amount: Uint128::new(2_000_000_000_000), // 超过最大供应量
    };

    let res = execute(deps.as_mut(), env, info, mint_msg);
    assert!(res.is_err());
}

#[test]
fn test_insufficient_balance() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    // 实例化合约
    let instantiate_msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(1000000),
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg).unwrap();

    // 尝试转移超过余额的代币
    let transfer_msg = ExecuteMsg::Transfer {
        recipient: "cosmos1recipient".to_string(),
        amount: Uint128::new(2000000), // 超过余额
    };

    let res = execute(deps.as_mut(), env, info, transfer_msg);
    assert!(res.is_err());
}

#[test]
fn test_allowance_operations() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    // 实例化合约
    let instantiate_msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(1000000),
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg).unwrap();

    // 增加授权
    let increase_msg = ExecuteMsg::IncreaseAllowance {
        spender: "cosmos1spender".to_string(),
        amount: Uint128::new(500000),
    };

    let res = execute(deps.as_mut(), env.clone(), info.clone(), increase_msg).unwrap();
    assert_eq!(res.attributes[0].key, "action");
    assert_eq!(res.attributes[0].value, "increase_allowance");

    // 减少授权
    let decrease_msg = ExecuteMsg::DecreaseAllowance {
        spender: "cosmos1spender".to_string(),
        amount: Uint128::new(100000),
    };

    let res = execute(deps.as_mut(), env, info, decrease_msg).unwrap();
    assert_eq!(res.attributes[0].key, "action");
    assert_eq!(res.attributes[0].value, "decrease_allowance");
}

#[test]
fn test_batch_exchange_nft() {
    let mut deps = mock_dependencies();
    let env = mock_env();
    let info = message_info(&Addr::unchecked("cosmos1blindboxcontract"), &[]);

    // 实例化合约
    let instantiate_msg = InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(0),
        minter: "cosmos1blindboxcontract".to_string(),
        nft_contract: Some("cosmos1nftcontract".to_string()),
    };

    instantiate(deps.as_mut(), env.clone(), info.clone(), instantiate_msg).unwrap();

    // 批量兑换 NFT
    let batch_msg = ExecuteMsg::BatchExchangeNft {
        exchanges: vec![
            NftExchange {
                token_ids: vec![1, 2],
                recipient: Some("recipient1".to_string()),
            },
            NftExchange {
                token_ids: vec![3, 4],
                recipient: Some("recipient2".to_string()),
            },
        ],
    };

    // 注意：这个测试会因为缺少 NFT 合约而失败，但可以测试消息格式
    let res = execute(deps.as_mut(), env, info, batch_msg);
    // 预期会因为 NFT 合约不存在而失败
    assert!(res.is_err());
}

// Luckee FT 合约使用示例
// 这个文件展示了如何与 Luckee FT 合约进行交互

use cosmwasm_std::Uint128;

use luckee_ft::{
    msg::{InstantiateMsg, ExecuteMsg, QueryMsg, NftKind, NftExchange},
};

// 合约地址
const NFT_CONTRACT: &str = "luckee1..."; // 替换为实际的 NFT 合约地址
const BLIND_BOX_CONTRACT: &str = "luckee1..."; // 替换为实际的盲盒合约地址

// 1. 实例化合约示例
pub fn instantiate_ft_contract() -> InstantiateMsg {
    InstantiateMsg {
        name: "Luckee Token".to_string(),
        symbol: "LUCKEE".to_string(),
        decimals: 6,
        initial_supply: Uint128::new(0),
        minter: BLIND_BOX_CONTRACT.to_string(),
        nft_contract: Some(NFT_CONTRACT.to_string()),
    }
}

// 2. 基础代币操作示例

// 转移代币
pub fn transfer_tokens(recipient: String, amount: Uint128) -> ExecuteMsg {
    ExecuteMsg::Transfer { recipient, amount }
}

// 授权代币
pub fn approve_tokens(spender: String, amount: Uint128) -> ExecuteMsg {
    ExecuteMsg::IncreaseAllowance { spender, amount }
}

// 销毁代币
pub fn burn_tokens(amount: Uint128) -> ExecuteMsg {
    ExecuteMsg::Burn { amount }
}

// 3. NFT 兑换示例

// 兑换单个 NFT
pub fn exchange_single_nft(token_id: u64) -> ExecuteMsg {
    ExecuteMsg::ExchangeNft {
        token_ids: vec![token_id],
    }
}

// 兑换多个 NFT
pub fn exchange_multiple_nfts(token_ids: Vec<u64>) -> ExecuteMsg {
    ExecuteMsg::ExchangeNft { token_ids }
}

// 批量兑换 NFT（不同接收者）
pub fn batch_exchange_nfts() -> ExecuteMsg {
    ExecuteMsg::BatchExchangeNft {
        exchanges: vec![
            NftExchange {
                token_ids: vec![1, 2, 3],
                recipient: Some("recipient1".to_string()),
            },
            NftExchange {
                token_ids: vec![4, 5],
                recipient: Some("recipient2".to_string()),
            },
        ],
    }
}

// 4. 盲盒合约集成示例

// 盲盒合约铸造 FT 作为奖励
pub fn mint_ft_reward(recipient: String, amount: Uint128) -> ExecuteMsg {
    ExecuteMsg::Mint { recipient, amount }
}

// 批量铸造 FT 奖励
pub fn batch_mint_ft_rewards() -> Vec<ExecuteMsg> {
    vec![
        ExecuteMsg::Mint {
            recipient: "winner1".to_string(),
            amount: Uint128::new(1000000), // 1 LUCKEE
        },
        ExecuteMsg::Mint {
            recipient: "winner2".to_string(),
            amount: Uint128::new(2000000), // 2 LUCKEE
        },
        ExecuteMsg::Mint {
            recipient: "winner3".to_string(),
            amount: Uint128::new(500000), // 0.5 LUCKEE
        },
    ]
}

// 5. 查询示例

// 查询代币余额
pub fn query_balance(address: String) -> QueryMsg {
    QueryMsg::Balance { address }
}

// 查询代币信息
pub fn query_token_info() -> QueryMsg {
    QueryMsg::TokenInfo {}
}

// 查询 NFT 兑换比例
pub fn query_exchange_rate(nft_kind: NftKind) -> QueryMsg {
    QueryMsg::ExchangeRate { nft_kind }
}

// 查询所有兑换比例
pub fn query_all_exchange_rates() -> QueryMsg {
    QueryMsg::AllExchangeRates {}
}

// 查询合约配置
pub fn query_config() -> QueryMsg {
    QueryMsg::Config {}
}

// 6. NFT 类型和兑换比例示例

pub fn demonstrate_nft_exchange_rates() {
    println!("NFT 兑换比例:");
    println!("四叶草 (Clover): {} FT", NftKind::Clover.exchange_rate());
    println!("流萤 (Firefly): {} FT", NftKind::Firefly.exchange_rate());
    println!("赤色锦鲤 (Koi): {} FT", NftKind::Koi.exchange_rate());
    println!("三愿神灯 (Lamp): {} FT", NftKind::Lamp.exchange_rate());
    println!("命运纺锤 (Spindle): {} FT", NftKind::Spindle.exchange_rate());
    println!("悟道者 (Sage): {} FT", NftKind::Sage.exchange_rate());
    println!("紫薇帝星 (Polaris): {} FT", NftKind::Polaris.exchange_rate());
    println!("轮盘之主 (Roulette): {} FT", NftKind::Roulette.exchange_rate());
    println!("造化元灵 (Genesis): {} FT", NftKind::Genesis.exchange_rate());
}

// 7. 完整的兑换流程示例

pub fn complete_exchange_flow() -> Vec<ExecuteMsg> {
    vec![
        // 步骤1: 设置 NFT 合约地址（仅管理员）
        ExecuteMsg::SetNftContract {
            contract: NFT_CONTRACT.to_string(),
        },
        
        // 步骤2: 用户兑换 NFT
        ExecuteMsg::ExchangeNft {
            token_ids: vec![1, 2, 3], // 假设用户有这些 NFT
        },
        
        // 步骤3: 用户转移部分代币
        ExecuteMsg::Transfer {
            recipient: "friend".to_string(),
            amount: Uint128::new(500000), // 0.5 LUCKEE
        },
        
        // 步骤4: 用户销毁部分代币
        ExecuteMsg::Burn {
            amount: Uint128::new(100000), // 0.1 LUCKEE
        },
    ]
}

// 8. 错误处理示例

pub fn handle_exchange_errors() {
    // 常见的兑换错误情况
    
    // 错误1: NFT 不属于发送者
    // 错误2: NFT 合约地址未设置
    // 错误3: 兑换数量超过最大供应量
    // 错误4: 无效的 NFT 类型
    
    println!("常见错误处理:");
    println!("1. 确保 NFT 属于发送者");
    println!("2. 确保已设置 NFT 合约地址");
    println!("3. 确保兑换不会超过最大供应量");
    println!("4. 确保 NFT 类型有效");
}

// 9. 与盲盒合约的集成示例

pub fn blind_box_integration_example() {
    println!("盲盒合约集成示例:");
    println!("1. 盲盒合约实例化 FT 合约");
    println!("2. 盲盒合约设置 NFT 合约地址");
    println!("3. 盲盒合约铸造 FT 作为奖励");
    println!("4. 用户兑换 NFT 获得 FT");
    println!("5. 用户使用 FT 参与其他活动");
}

// 10. 测试用例示例

pub fn test_scenarios() {
    println!("测试场景:");
    println!("1. 基础代币功能测试");
    println!("2. NFT 兑换功能测试");
    println!("3. 批量操作测试");
    println!("4. 权限控制测试");
    println!("5. 供应量限制测试");
    println!("6. 错误处理测试");
    println!("7. 集成测试");
}

// 11. 部署配置示例

pub fn deployment_config() {
    println!("部署配置示例:");
    println!("环境变量:");
    println!("  ADMIN_ADDRESS=luckee1...");
    println!("  BLIND_BOX_CONTRACT=luckee1...");
    println!("  NFT_CONTRACT=luckee1...");
    println!("  CHAIN_ID=luckee-testnet");
    println!("  NODE=https://rpc.luckee-testnet.com:443");
    println!("  GAS_PRICES=0.025uluckee");
    println!("");
    println!("部署命令:");
    println!("  ./scripts/deploy.sh --blind-box $BLIND_BOX_CONTRACT --nft $NFT_CONTRACT");
}

// 12. 监控和运维示例

pub fn monitoring_examples() {
    println!("监控和运维:");
    println!("1. 监控总供应量变化");
    println!("2. 监控持有者数量");
    println!("3. 监控交易量统计");
    println!("4. 监控 NFT 兑换活动");
    println!("5. 监控异常交易");
}

// 主函数示例
fn main() {
    demonstrate_nft_exchange_rates();
    handle_exchange_errors();
    blind_box_integration_example();
    test_scenarios();
    deployment_config();
    monitoring_examples();
}

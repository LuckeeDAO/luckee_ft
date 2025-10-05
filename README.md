# Luckee FT (同质化代币) 合约

基于 CosmWasm 的同质化代币合约，专注于纯代币管理功能。在重构后的三合约架构中，负责代币铸造、销毁、转移和NFT兑换。

## 📋 项目信息

- **版本**：v2.0 (重构版本)
- **职责**：纯代币管理
- **权限**：只有激励合约可以铸造代币

## 🎯 核心功能

- **代币铸造**: 只有激励合约可以铸造代币
- **代币销毁**: 用户可销毁自己的代币
- **代币转移**: 支持转账和授权转账
- **NFT兑换**: 将NFT兑换为FT代币
- **CW20兼容**: 完全符合CW20标准

## NFT 兑换比例

| NFT 类型 | 稀有度等级 | FT 兑换数量 | 说明 |
|---------|-----------|------------|------|
| 四叶草 (Clover) | 0 - Common | 0.8 FT | 基础代币 |
| 流萤 (Firefly) | 1 - Uncommon | 1 FT | 1倍价值 |
| 赤色锦鲤 (Koi) | 2 - Rare | 4 FT | 4倍价值 |
| 三愿神灯 (Lamp) | 3 - Epic | 20 FT | 20倍价值 |
| 命运纺锤 (Spindle) | 4 - Legendary | 200 FT | 200倍价值 |
| 悟道者 (Sage) | 5 - Mythic | 2,000 FT | 2000倍价值 |
| 紫薇帝星 (Polaris) | 6 - Divine | 20,000 FT | 20000倍价值 |
| 轮盘之主 (Roulette) | 7 - Transcendent | 200,000 FT | 200000倍价值 |
| 造化元灵 (Genesis) | 8 - Genesis | 2,000,000 FT | 2000000倍价值 |

## 项目结构

```
luckee_ft/
├── src/
│   ├── contract.rs           # 合约入口点
│   ├── msg.rs               # 消息定义
│   ├── state.rs             # 状态管理
│   ├── execute.rs           # 执行逻辑
│   ├── query.rs             # 查询逻辑
│   ├── error.rs             # 错误定义
│   ├── nft_integration.rs   # NFT集成功能
│   ├── blind_box_integration.rs # 盲盒集成功能
│   └── lib.rs               # 库入口
├── tests/                   # 测试文件
├── docs/                    # 文档
├── scripts/                 # 部署脚本
└── examples/                # 示例代码
```

## 快速开始

### 1. 构建合约

```bash
# 安装依赖
cargo build

# 优化构建
RUSTFLAGS='-C link-arg=-s' cargo build --release --target wasm32-unknown-unknown

# 压缩wasm文件
wasm-opt -Os target/wasm32-unknown-unknown/release/luckee_ft.wasm -o target/wasm32-unknown-unknown/release/luckee_ft_optimized.wasm
```

### 2. 运行测试

```bash
cargo test
```

### 3. 部署到测试网

```bash
# 设置环境变量
export BLIND_BOX_CONTRACT="your_blind_box_address"
export NFT_CONTRACT="your_nft_address"

# 运行部署脚本
./scripts/deploy.sh --blind-box $BLIND_BOX_CONTRACT --nft $NFT_CONTRACT
```

## 合约接口

### 实例化消息

```rust
pub struct InstantiateMsg {
    pub name: String,                    // 代币名称
    pub symbol: String,                  // 代币符号
    pub decimals: u8,                    // 小数位数
    pub initial_supply: Uint128,        // 初始供应量
    pub minter: String,                  // 铸造者地址 (盲盒合约)
    pub nft_contract: Option<String>,    // NFT合约地址
}
```

### 执行消息

```rust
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
}
```

### 查询消息

```rust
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
}
```

## 使用示例

### 1. 实例化合约

```rust
let msg = InstantiateMsg {
    name: "Luckee Token".to_string(),
    symbol: "LUCKEE".to_string(),
    decimals: 6,
    initial_supply: Uint128::new(0),
    minter: "blind_box_contract_address".to_string(),
    nft_contract: Some("nft_contract_address".to_string()),
};
```

### 2. 兑换 NFT 为 FT

```rust
let msg = ExecuteMsg::ExchangeNft {
    token_ids: vec![1, 2, 3],
};
```

### 3. 批量兑换 NFT

```rust
let msg = ExecuteMsg::BatchExchangeNft {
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
```

### 4. 铸造代币 (仅限盲盒合约)

```rust
let msg = ExecuteMsg::Mint {
    recipient: "winner_address".to_string(),
    amount: Uint128::new(1000000), // 1 LUCKEE
};
```

## 🔗 合约协作

```
业务合约 → 激励合约 → LuckeeFT (铸造代币)
                ↓
            DD Registry (查询积分)
```

**权限控制**：
- 只有激励合约可以铸造代币
- 用户只能销毁自己的代币
- 管理员可以更新配置

## 🚀 快速开始

### 构建
```bash
cargo build --release --target wasm32-unknown-unknown
cosmwasm-opt target/wasm32-unknown-unknown/release/luckee_ft.wasm
```

### 部署
```bash
# 上传合约
wasmd tx wasm store luckee_ft_optimized.wasm --from admin --gas auto --yes

# 实例化合约
wasmd tx wasm instantiate $CODE_ID '{
  "name":"Luckee Token",
  "symbol":"LUCKEE", 
  "decimals":6,
  "initial_supply":"0",
  "minter":"'$INCENTIVE_CONTRACT'"
}' --from admin --label "luckee-ft" --yes
```

## 📚 文档

- [结构化需求规格说明书](docs/01-结构化需求规格说明书.md)
- [精确接口契约](docs/02-精确接口契约.md)
- [架构与设计约束](docs/03-架构与设计约束.md)
- [非功能性需求量化指标](docs/04-非功能性需求量化指标.md)
- [过程与决策记录](docs/05-过程与决策记录.md)
- [验证与质量保障](docs/06-验证与质量保障.md)
- [部署与运维](docs/07-部署与运维.md)

## 📄 许可证

MIT License

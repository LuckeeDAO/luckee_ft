#[cfg(test)]
mod tests {
    use cosmwasm_std::testing::{mock_dependencies, mock_env, message_info};
    use cosmwasm_std::{coins, from_json, Addr, Uint128, Empty};
    use cw_multi_test::{App, Contract, ContractWrapper, Executor};

    use crate::contract::{execute, instantiate, query};
    use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg};

    fn mock_app() -> App {
        App::default()
    }

    fn contract_template() -> Box<dyn Contract<Empty>> {
        let contract = ContractWrapper::new(instantiate, execute, query);
        Box::new(contract)
    }

    #[test]
    fn test_referral_system_initialization() {
        let mut deps = mock_dependencies();
        let env = mock_env();
        let info = message_info(&Addr::unchecked("admin"), &coins(1000, "uluckee"));

        let msg = InstantiateMsg {
            name: "Luckee Token".to_string(),
            symbol: "LUCKEE".to_string(),
            decimals: 6,
            initial_supply: Uint128::new(1000000000), // 1000 LUCKEE
            minter: "minter".to_string(),
            nft_contract: None,
        };

        let res = instantiate(deps.as_mut(), env, info, msg).unwrap();
        assert_eq!(res.messages.len(), 0);

        // 查询推荐配置
        let query_msg = QueryMsg::ReferralConfig {};
        let res = query(deps.as_ref(), mock_env(), query_msg).unwrap();
        let config: crate::referral::ReferralConfigResponse = from_json(res).unwrap();
        assert!(config.config.enabled);
        assert_eq!(config.config.referrer_base_rate.to_string(), "0.05");
        assert_eq!(config.config.referee_bonus_rate.to_string(), "0.02");
    }

    #[test]
    fn test_set_referrer() {
        let mut app = mock_app();
        let code_id = app.store_code(contract_template());

        let msg = InstantiateMsg {
            name: "Luckee Token".to_string(),
            symbol: "LUCKEE".to_string(),
            decimals: 6,
            initial_supply: Uint128::new(1000000000),
            minter: "minter".to_string(),
            nft_contract: None,
        };

        let contract_addr = app
            .instantiate_contract(
                code_id,
                Addr::unchecked("admin"),
                &msg,
                &coins(1000, "uluckee"),
                "luckee-ft",
                None,
            )
            .unwrap();

        // 先给推荐人一些代币和交易历史
        let mint_msg = ExecuteMsg::Mint {
            recipient: "referrer".to_string(),
            amount: Uint128::new(2000000000), // 2000 LUCKEE
        };
        app.execute_contract(
            Addr::unchecked("minter"),
            contract_addr.clone(),
            &mint_msg,
            &[],
        )
        .unwrap();

        // 模拟一些交易来建立交易历史
        let transfer_msg = ExecuteMsg::Transfer {
            recipient: "user1".to_string(),
            amount: Uint128::new(100000000), // 100 LUCKEE
        };
        app.execute_contract(
            Addr::unchecked("referrer"),
            contract_addr.clone(),
            &transfer_msg,
            &[],
        )
        .unwrap();

        let transfer_msg2 = ExecuteMsg::Transfer {
            recipient: "user2".to_string(),
            amount: Uint128::new(100000000), // 100 LUCKEE
        };
        app.execute_contract(
            Addr::unchecked("referrer"),
            contract_addr.clone(),
            &transfer_msg2,
            &[],
        )
        .unwrap();

        // 现在设置推荐关系
        let set_referrer_msg = ExecuteMsg::SetReferrer {
            referrer: "referrer".to_string(),
        };
        let res = app.execute_contract(
            Addr::unchecked("referee"),
            contract_addr.clone(),
            &set_referrer_msg,
            &[],
        );
        
        // 应该成功
        assert!(res.is_ok());

        // 查询推荐关系
        let query_msg = QueryMsg::ReferralRelation {
            address: "referee".to_string(),
        };
        let res: cosmwasm_std::Binary = app.wrap().query_wasm_smart(contract_addr.clone(), &query_msg).unwrap();
        let relation: crate::referral::ReferralRelationResponse = from_json(res).unwrap();
        assert!(relation.relation.is_some());
        assert_eq!(relation.relation.unwrap().referrer, Addr::unchecked("referrer"));
    }

    #[test]
    fn test_referral_reward_distribution() {
        let mut app = mock_app();
        let code_id = app.store_code(contract_template());

        let msg = InstantiateMsg {
            name: "Luckee Token".to_string(),
            symbol: "LUCKEE".to_string(),
            decimals: 6,
            initial_supply: Uint128::new(1000000000),
            minter: "minter".to_string(),
            nft_contract: None,
        };

        let contract_addr = app
            .instantiate_contract(
                code_id,
                Addr::unchecked("admin"),
                &msg,
                &coins(1000, "uluckee"),
                "luckee-ft",
                None,
            )
            .unwrap();

        // 给推荐人和被推荐人一些代币
        let mint_msg = ExecuteMsg::Mint {
            recipient: "referrer".to_string(),
            amount: Uint128::new(2000000000), // 2000 LUCKEE
        };
        app.execute_contract(
            Addr::unchecked("minter"),
            contract_addr.clone(),
            &mint_msg,
            &[],
        )
        .unwrap();

        let mint_msg2 = ExecuteMsg::Mint {
            recipient: "referee".to_string(),
            amount: Uint128::new(1000000000), // 1000 LUCKEE
        };
        app.execute_contract(
            Addr::unchecked("minter"),
            contract_addr.clone(),
            &mint_msg2,
            &[],
        )
        .unwrap();

        // 建立推荐关系
        let set_referrer_msg = ExecuteMsg::SetReferrer {
            referrer: "referrer".to_string(),
        };
        app.execute_contract(
            Addr::unchecked("referee"),
            contract_addr.clone(),
            &set_referrer_msg,
            &[],
        )
        .unwrap();

        // 被推荐人进行交易（应该触发推荐奖励）
        let transfer_msg = ExecuteMsg::Transfer {
            recipient: "user1".to_string(),
            amount: Uint128::new(200000000), // 200 LUCKEE
        };
        let res = app.execute_contract(
            Addr::unchecked("referee"),
            contract_addr.clone(),
            &transfer_msg,
            &[],
        );
        
        // 应该成功
        assert!(res.is_ok());

        // 查询推荐统计
        let query_msg = QueryMsg::ReferralStats {
            address: "referrer".to_string(),
        };
        let res: cosmwasm_std::Binary = app.wrap().query_wasm_smart(contract_addr.clone(), &query_msg).unwrap();
        let stats: crate::referral::ReferralStatsResponse = from_json(res).unwrap();
        
        // 应该有推荐奖励
        assert!(stats.stats.total_rewards_earned > Uint128::zero());
    }

    #[test]
    fn test_self_referral_prevention() {
        let mut app = mock_app();
        let code_id = app.store_code(contract_template());

        let msg = InstantiateMsg {
            name: "Luckee Token".to_string(),
            symbol: "LUCKEE".to_string(),
            decimals: 6,
            initial_supply: Uint128::new(1000000000),
            minter: "minter".to_string(),
            nft_contract: None,
        };

        let contract_addr = app
            .instantiate_contract(
                code_id,
                Addr::unchecked("admin"),
                &msg,
                &coins(1000, "uluckee"),
                "luckee-ft",
                None,
            )
            .unwrap();

        // 尝试自推荐
        let set_referrer_msg = ExecuteMsg::SetReferrer {
            referrer: "user".to_string(),
        };
        let res = app.execute_contract(
            Addr::unchecked("user"),
            contract_addr.clone(),
            &set_referrer_msg,
            &[],
        );
        
        // 应该失败
        assert!(res.is_err());
    }
}

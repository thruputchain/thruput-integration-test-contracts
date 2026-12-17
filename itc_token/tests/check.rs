use itc_token as token;

#[test]
fn run_test() {
    let env = thruput_sdk::TestEnvironment::no_cost();
    let test_contract = token::register_mock_contract(&env);

    token_native_test::test_token_contract(env, test_contract.as_hash());
}

#[test]
fn initialization_and_mint_failures_are_typed() {
    use thruput_sdk::*;
    use token::interface::{TokenClient, TokenError, TokenMintClient};

    let env = TestEnvironment::no_cost();
    let contract = token::register_mock_contract(&env);
    let address = ContractAddress::named("token");
    let owner = ContractAddress::named("owner");
    let other = ContractAddress::named("other");
    env.setup_create_deployment(&address, &contract.as_contract());
    env.transact(|tx| {
        tx.call(&owner).run(|| {
            token::FixtureInitClient::new(&address).initialize(&owner);
        })
    })
    .assert_success();
    env.advance_block();

    let result = env.transact(|tx| {
        tx.call(&other).run(|| {
            let init = token::FixtureInitClient::new(&address);
            assert_eq!(
                init.try_initialize(&other).unwrap_err().try_as(),
                Some(TokenError::AlreadyInitialized)
            );
            let mint = TokenMintClient::new(&address);
            assert_eq!(
                mint.try_mint(&other, 1).unwrap_err().try_as(),
                Some(TokenError::MustBeContractOwner)
            );
            assert_eq!(TokenClient::new(&address).total_supply(), 0);
        })
    });
    result.assert_success();
    result.assert_no_events();
}

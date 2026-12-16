//! An implementation of Token without the storage layer.

// If the interface's `Amount` type changes away from `i128`, our casts
// below will be necessary
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::useless_conversion)]

use crate::interface::*;
use thruput_sdk::*;

#[cfg(feature = "checked")]
// use checked nnint operation to fail before commit
use thruput_sdk::non_negative_int_strict_inc as non_negative_int_inc;

// Compute keys for storing things

fn get_owner_key() -> StorageKey {
    b"owner".hash().into()
}

fn get_total_supply_key() -> StorageKey {
    b"total_supply".hash().into()
}

fn get_balance_key(addr: &ContractAddress) -> StorageKey {
    (b"balance", addr).hash().into()
}

fn get_allowance_key(owner: &ContractAddress, spender: &ContractAddress) -> StorageKey {
    (b"allowance", owner, spender).hash().into()
}

// Read/write permanent state

fn get_owner() -> ContractAddress {
    bytestring_get_sized(&get_owner_key()).into()
}

fn ensure_caller_is_owner() {
    let caller = get_caller();
    let owner = get_owner();

    ensure(caller == owner, TokenError::MustBeContractOwner)
}

fn add_to_total_supply(diff: Difference) {
    non_negative_int_inc(&get_total_supply_key(), diff)
}

#[inline(never)]
fn add_to_balance(addr: &ContractAddress, diff: Difference) {
    // The standard error contract: a balance outside the non-negative
    // range throws TokenError::TooLarge. try_strict_inc reports the
    // failure instead of aborting, with no extra pre-check roundtrip.
    non_negative_int_try_strict_inc(&get_balance_key(addr), diff)
        .unwrap_or_else(|_| throw(TokenError::TooLarge))
}

fn add_to_allowance(owner: &ContractAddress, spender: &ContractAddress, diff: Difference) {
    non_negative_int_try_strict_inc(&get_allowance_key(owner, spender), diff)
        .unwrap_or_else(|_| throw(TokenError::TooLarge))
}

#[thruput_sdk::storage]
pub struct TestToken;

#[contract]
impl Token for TestToken {
    fn transfer(&mut self, to: &ContractAddress, amount: Amount) {
        let caller = get_caller();
        let diff = check_amount(amount);
        add_to_balance(&caller, -diff);
        add_to_balance(to, diff);

        TransferEvent::new(&caller, to, amount).log();
    }

    fn transfer_from(
        &mut self,
        owner: &ContractAddress,
        receiver: &ContractAddress,
        amount: Amount,
    ) {
        let spender = get_caller();
        let diff = check_amount(amount);
        // Spending one's own tokens needs no allowance.
        if owner != &spender {
            add_to_allowance(owner, &spender, -diff);
        }
        add_to_balance(owner, -diff);
        add_to_balance(receiver, diff);

        TransferEvent::new(owner, receiver, amount).log();
    }

    fn adjust_allowance(&mut self, spender: &ContractAddress, difference: Difference) {
        let owner = get_caller();
        let key = get_allowance_key(&owner, spender);
        non_negative_int_try_strict_inc(&key, difference)
            .unwrap_or_else(|_| throw(TokenError::TooLarge));
        AllowanceChangeEvent::new(&owner, spender, difference).log();
    }

    fn delete_allowance(&mut self, spender: &ContractAddress) {
        let owner = get_caller();
        let removed = self.allowance(&owner, spender);
        delete_exclusive(&get_allowance_key(&owner, spender));
        AllowanceDeleteEvent::new(&owner, spender, removed).log();
    }

    fn allowance(&self, owner: &ContractAddress, spender: &ContractAddress) -> Amount {
        non_negative_int_try_get(&get_allowance_key(owner, spender))
            .none_if_missing()
            .unwrap_or(0) as Amount
    }

    fn get_balance_of(&self, addr: &ContractAddress) -> Amount {
        non_negative_int_try_get(&get_balance_key(addr))
            .none_if_missing()
            .unwrap_or(0) as Amount
    }

    fn get_balance(&self) -> Amount {
        self.get_balance_of(&get_caller())
    }

    fn total_supply(&self) -> Amount {
        non_negative_int_try_get(&get_total_supply_key())
            .none_if_missing()
            .unwrap_or(0) as Amount
    }
}

#[contract]
impl thruput_token_if::TokenBalanceCleanup for TestToken {
    fn delete_balance(&mut self) {
        let key = get_balance_key(&get_caller());
        let balance = non_negative_int_try_get(&key)
            .none_if_missing()
            .unwrap_or(0);
        ensure(balance == 0, TokenError::BalanceNotZero);
        delete_exclusive(&key);
    }
}

#[contract(version = "0.1.0", throws = TokenError)]
pub trait FixtureInit {
    fn initialize(&mut self, contract_owner: &ContractAddress);
}

#[contract]
impl FixtureInit for TestToken {
    fn initialize(&mut self, contract_owner: &ContractAddress) {
        let key = get_owner_key();

        // Make sure we haven't already been initialized
        ensure(!bytestring_exists(&key), TokenError::AlreadyInitialized);

        // Store ourselves
        bytestring_set(&key, contract_owner.as_ref());
    }
}

#[contract]
impl TokenMint for TestToken {
    fn mint(&mut self, receiver: &ContractAddress, amount: Amount) {
        ensure_caller_is_owner();

        let diff = check_amount(amount);
        add_to_balance(receiver, diff);
        add_to_total_supply(diff);

        MintEvent::new(receiver, amount).log();
    }
}

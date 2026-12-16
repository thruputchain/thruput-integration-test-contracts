//! Token implementation without storage feature

#![cfg_attr(not(feature = "std"), no_std)]

pub use thruput_token_if as interface;

pub use interface::TokenClient;

// This is required if the logging feature is enabled
#[cfg(feature = "alloc")]
extern crate alloc;

// An implementation of the contract interface
thruput_sdk::declare_mock_contract!();
mod implementation;

pub use implementation::{FixtureInitClient, TestToken};

pub use interface::Token;

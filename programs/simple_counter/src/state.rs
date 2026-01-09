//! Program state types.

use borsh::{BorshDeserialize, BorshSerialize};

/// Persistent state stored in the counter account.
#[derive(Clone, Debug, Default, Eq, PartialEq, BorshDeserialize, BorshSerialize)]
pub struct CounterAccount {
    /// The current counter value.
    pub count: u64,
}

impl CounterAccount {
    /// The exact number of bytes required to serialize this account.
    pub const LEN: usize = 8;
}

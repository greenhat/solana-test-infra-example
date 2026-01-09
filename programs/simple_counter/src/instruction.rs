//! Instruction definitions and helpers.

use solana_program::{
    instruction::{AccountMeta, Instruction},
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::error::SimpleCounterError;

/// Program instructions supported by `simple_counter`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SimpleCounterInstruction {
    /// Increment the counter stored in the provided counter account.
    ///
    /// Accounts (in order):
    /// 0. `[writable]` Counter account (owned by this program).
    /// 1. `[signer]` Authority account.
    Increment,
}

impl SimpleCounterInstruction {
    /// Unpacks an instruction from its byte representation.
    pub fn unpack(input: &[u8]) -> Result<Self, ProgramError> {
        let (&tag, rest) = input
            .split_first()
            .ok_or(SimpleCounterError::InvalidInstruction)?;
        if !rest.is_empty() {
            return Err(SimpleCounterError::InvalidInstruction.into());
        }
        match tag {
            0 => Ok(Self::Increment),
            _ => Err(SimpleCounterError::InvalidInstruction.into()),
        }
    }

    /// Packs an instruction into its byte representation.
    pub fn pack(self) -> Vec<u8> {
        match self {
            Self::Increment => vec![0],
        }
    }
}

/// Creates an `Increment` instruction for the `simple_counter` program.
pub fn increment(program_id: Pubkey, counter: Pubkey, authority: Pubkey) -> Instruction {
    Instruction::new_with_bytes(
        program_id,
        &SimpleCounterInstruction::Increment.pack(),
        vec![
            AccountMeta::new(counter, false),
            AccountMeta::new_readonly(authority, true),
        ],
    )
}

//! Program-specific errors.

use solana_program::program_error::ProgramError;

/// Errors returned by the `simple_counter` program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SimpleCounterError {
    /// The provided instruction data is invalid.
    InvalidInstruction = 0,
    /// The authority account did not sign the transaction.
    MissingRequiredSignature = 1,
    /// The counter value overflowed when incrementing.
    CounterOverflow = 2,
}

impl From<SimpleCounterError> for ProgramError {
    /// Converts a program-specific error into Solana's `ProgramError`.
    fn from(value: SimpleCounterError) -> Self {
        ProgramError::Custom(value as u32)
    }
}

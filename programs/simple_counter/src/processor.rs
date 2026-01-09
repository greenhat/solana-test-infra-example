//! Instruction processing logic.

use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use crate::{
    error::SimpleCounterError, instruction::SimpleCounterInstruction, state::CounterAccount,
};

/// Program entrypoint implementation.
pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo<'_>],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = SimpleCounterInstruction::unpack(instruction_data)?;
    match instruction {
        SimpleCounterInstruction::Increment => process_increment(program_id, accounts),
    }
}

/// Handles the `Increment` instruction.
pub fn process_increment(program_id: &Pubkey, accounts: &[AccountInfo<'_>]) -> ProgramResult {
    let mut accounts_iter = accounts.iter();
    let counter_account = next_account_info(&mut accounts_iter)?;
    let authority_account = next_account_info(&mut accounts_iter)?;

    if !authority_account.is_signer {
        return Err(SimpleCounterError::MissingRequiredSignature.into());
    }

    if counter_account.owner != program_id {
        return Err(ProgramError::IncorrectProgramId);
    }

    if counter_account.data_len() < CounterAccount::LEN {
        return Err(ProgramError::InvalidAccountData);
    }

    let mut data = counter_account.try_borrow_mut_data()?;
    let mut counter = CounterAccount::try_from_slice(&data)?;
    counter.count = counter
        .count
        .checked_add(1)
        .ok_or(SimpleCounterError::CounterOverflow)?;
    counter.serialize(&mut &mut data[..])?;
    Ok(())
}

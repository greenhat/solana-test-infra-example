//! Integration tests for the `simple_counter` program using the Mollusk SVM harness.

use borsh::BorshDeserialize;
use mollusk_svm::{result::Check, Mollusk};
use solana_account::Account;
use solana_instruction::{AccountMeta, Instruction};
use solana_pubkey::Pubkey;

use simple_counter::state::CounterAccount;

fn set_default_sbf_out_dir() {
    // `cargo build-sbf` defaults to `target/deploy`, but Mollusk searches
    // `SBF_OUT_DIR` (and other locations). Keep everything in the workspace-level target dir.
    let sbf_out_dir = format!("{}/../../target/deploy", env!("CARGO_MANIFEST_DIR"));
    std::env::set_var("SBF_OUT_DIR", sbf_out_dir);
}

fn counter_account(program_id: &Pubkey, lamports: u64, count: u64) -> Account {
    let mut data = vec![0u8; CounterAccount::LEN];
    data.copy_from_slice(&count.to_le_bytes());
    Account {
        lamports,
        data,
        owner: *program_id,
        executable: false,
        rent_epoch: 0,
    }
}

#[test]
fn increment_counter_happy_path() {
    set_default_sbf_out_dir();

    let program_id = Pubkey::new_unique();
    let mollusk = Mollusk::new(&program_id, "simple_counter");

    let counter = Pubkey::new_unique();
    let authority = Pubkey::new_unique();

    let instruction = Instruction::new_with_bytes(
        program_id,
        &[0],
        vec![
            AccountMeta::new(counter, false),
            AccountMeta::new_readonly(authority, true),
        ],
    );

    let accounts = vec![
        (counter, counter_account(&program_id, 1_000_000, 0)),
        (authority, Account::default()),
    ];

    let expected = 1u64.to_le_bytes();
    let checks = vec![
        Check::success(),
        Check::account(&counter).data_slice(0, &expected).build(),
    ];

    mollusk.process_and_validate_instruction(&instruction, &accounts, &checks);
}

#[test]
fn increment_requires_authority_signer_meta() {
    set_default_sbf_out_dir();

    let program_id = Pubkey::new_unique();
    let mollusk = Mollusk::new(&program_id, "simple_counter");

    let counter = Pubkey::new_unique();
    let authority = Pubkey::new_unique();

    // In Mollusk, signature verification is not modeled. A common pattern is to treat
    // `AccountMeta::is_signer` as the source of truth for `AccountInfo::is_signer`.
    let instruction = Instruction::new_with_bytes(
        program_id,
        &[0],
        vec![
            AccountMeta::new(counter, false),
            AccountMeta::new_readonly(authority, false),
        ],
    );

    let accounts = vec![
        (counter, counter_account(&program_id, 1_000_000, 0)),
        (authority, Account::default()),
    ];

    let result = mollusk.process_instruction(&instruction, &accounts);
    assert_eq!(
        result.raw_result,
        Err(solana_instruction::error::InstructionError::Custom(1))
    );

    let resulting_counter = result
        .resulting_accounts
        .iter()
        .find(|(k, _)| k == &counter)
        .expect("missing counter account")
        .1
        .clone();
    let counter_state = CounterAccount::try_from_slice(&resulting_counter.data)
        .expect("counter account should be Borsh-deserializable");
    assert_eq!(counter_state.count, 0);
}

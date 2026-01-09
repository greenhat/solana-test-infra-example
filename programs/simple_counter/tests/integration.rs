//! Integration tests for the `simple_counter` program using `solana-program-test`.

use borsh::BorshDeserialize;
use simple_counter::{instruction, state::CounterAccount};
use solana_program_test::{processor, ProgramTest};
use solana_sdk::{
    account::Account,
    signature::{Keypair, Signer},
    transaction::Transaction,
};

/// Loads and deserializes the counter account state.
async fn load_counter(
    program_test_ctx: &solana_program_test::ProgramTestContext,
    counter_pubkey: solana_sdk::pubkey::Pubkey,
) -> anyhow::Result<CounterAccount> {
    let account = program_test_ctx
        .banks_client
        .get_account(counter_pubkey)
        .await?
        .ok_or_else(|| anyhow::anyhow!("missing counter account"))?;
    Ok(CounterAccount::try_from_slice(&account.data)?)
}

/// Increments the counter once and verifies the state change.
#[tokio::test]
async fn increment_counter_happy_path() -> anyhow::Result<()> {
    let program_id = solana_sdk::pubkey::Pubkey::new_unique();
    let counter = Keypair::new();

    let mut program_test = ProgramTest::new(
        "simple_counter",
        program_id,
        processor!(simple_counter::processor::process_instruction),
    );
    program_test.add_account(
        counter.pubkey(),
        Account {
            lamports: 1_000_000_000,
            data: vec![0; CounterAccount::LEN],
            owner: program_id,
            executable: false,
            rent_epoch: 0,
        },
    );
    let ctx = program_test.start_with_context().await;

    let authority = ctx.payer.pubkey();
    let ix = instruction::increment(program_id, counter.pubkey(), authority);

    let blockhash = ctx.banks_client.get_latest_blockhash().await?;
    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&ctx.payer.pubkey()),
        &[&ctx.payer],
        blockhash,
    );
    ctx.banks_client.process_transaction(tx).await?;

    let counter_state = load_counter(&ctx, counter.pubkey()).await?;
    assert_eq!(counter_state.count, 1);
    Ok(())
}

/// Verifies increment fails when the authority account does not sign.
#[tokio::test]
async fn increment_requires_signature() -> anyhow::Result<()> {
    let program_id = solana_sdk::pubkey::Pubkey::new_unique();
    let counter = Keypair::new();
    let alt_payer = Keypair::new();

    let mut program_test = ProgramTest::new(
        "simple_counter",
        program_id,
        processor!(simple_counter::processor::process_instruction),
    );
    program_test.add_account(
        counter.pubkey(),
        Account {
            lamports: 1_000_000_000,
            data: vec![0; CounterAccount::LEN],
            owner: program_id,
            executable: false,
            rent_epoch: 0,
        },
    );
    program_test.add_account(
        alt_payer.pubkey(),
        Account {
            lamports: 1_000_000_000,
            data: vec![],
            owner: solana_system_interface::program::id(),
            executable: false,
            rent_epoch: 0,
        },
    );
    let ctx = program_test.start_with_context().await;

    let authority = ctx.payer.pubkey();
    let ix = instruction::increment(program_id, counter.pubkey(), authority);

    let blockhash = ctx.banks_client.get_latest_blockhash().await?;
    let mut tx = Transaction::new_with_payer(&[ix], Some(&alt_payer.pubkey()));
    // Deliberately omit the `authority` signature (which the instruction requires).
    tx.partial_sign(&[&alt_payer], blockhash);
    let err = ctx.banks_client.process_transaction(tx).await.unwrap_err();

    // The exact error mapping can vary; asserting that the transaction fails is sufficient here.
    let err_str = format!("{err:?}");
    assert!(
        err_str.contains("SignatureFailure")
            || err_str.contains("MissingRequiredSignature")
            || err_str.contains("Custom"),
        "unexpected error: {err_str}"
    );
    Ok(())
}

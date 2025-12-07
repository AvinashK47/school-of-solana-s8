//-------------------------------------------------------------------------------
use crate::errors::VaultError;
use crate::events::WithdrawEvent;
use crate::state::Vault;
///
/// TASK: Implement the withdraw functionality for the on-chain vault
///
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
///
///-------------------------------------------------------------------------------
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    // TODO: Add required accounts and constraints
    #[account(mut)]
    pub vault_authority: Signer<'info>,
    #[account(mut, seeds = [b"vault", vault_authority.key().as_ref()], bump)]
    pub vault: Account<'info, Vault>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    // TODO: Implement withdraw functionality
    let vault = &ctx.accounts.vault;

    require!(!vault.locked, VaultError::VaultLocked);

    let vault_info = vault.to_account_info();
    let authority_info = ctx.accounts.vault_authority.to_account_info();

    let vault_balance = vault_info.lamports();
    require!(vault_balance >= amount, VaultError::InsufficientBalance);

    let authority_balance = authority_info.lamports();
    let new_vault_balance = vault_balance
        .checked_sub(amount)
        .ok_or(VaultError::Overflow)?;
    let new_authority_balance = authority_balance
        .checked_add(amount)
        .ok_or(VaultError::Overflow)?;

    **vault_info.try_borrow_mut_lamports()? = new_vault_balance;
    **authority_info.try_borrow_mut_lamports()? = new_authority_balance;

    emit!(WithdrawEvent {
        amount,
        vault_authority: ctx.accounts.vault_authority.key(),
        vault: vault.key(),
    });

    Ok(())
}

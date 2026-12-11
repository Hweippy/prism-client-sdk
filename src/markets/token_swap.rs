use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use super::{push_ro, push_w};

/// SPL Token Swap's own deployment (market 39).
pub const SPL_TOKEN_SWAP: Pubkey = Pubkey::from_str_const("SwaPpA9LAaLfeLi3a68M4DjnLqgtticKg6CnyNwgAC8");
/// Orca Token Swap v1 (market 40).
pub const ORCA_TOKEN_SWAP_V1: Pubkey = Pubkey::from_str_const("DjVE6JNiYqPL2QXyCUUh8rNjHrbz9hXHNYt99MQ59qw1");
/// Orca Token Swap v2 (market 41).
pub const ORCA_TOKEN_SWAP_V2: Pubkey = Pubkey::from_str_const("9W959DqEETiGZocYWCQPaJ6sBmUzgfxXfqGeTEdp3aQP");

/// Accounts for Prism's SPL Token Swap family (markets 39 to 41): the same
/// pool layout (`SwapV1`, 324 bytes) on three programs. The market variant
/// picks the program.
///
/// Side A is the pool's token A, side B its token B. Prism sizes routes on
/// the constant-product pools; the fixed-amount route takes every curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenSwapAccounts {
    pub pool: Pubkey,
    /// `create_program_address([pool, [nonce]], program)`, the nonce at pool
    /// data offset 2.
    pub authority: Pubkey,
    /// Pool data offset 35: token A's vault.
    pub vault_a: Pubkey,
    /// Pool data offset 67: token B's vault.
    pub vault_b: Pubkey,
    /// Pool data offset 99: the pool (LP) mint.
    pub pool_mint: Pubkey,
    /// Pool data offset 195: the fee account. Pass it even when it is closed
    /// on chain (a pool whose owner fee is 0 never reads it).
    pub fee_account: Pubkey,
}

pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: TokenSwapAccounts, program: Pubkey) {
    push_ro(out, accounts.pool);
    push_ro(out, accounts.authority);
    push_w(out, accounts.vault_a);
    push_w(out, accounts.vault_b);
    push_w(out, accounts.pool_mint);
    push_w(out, accounts.fee_account);
    push_ro(out, program);
}

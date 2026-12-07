use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use super::{push_ro, push_w};

/// The 1DEX program (market 35).
pub const ONEDEX: Pubkey = Pubkey::from_str_const("DEXYosS6oEGvk8uCDayvwEZz4qEyDJRf9nFgYCaqPMTm");
/// 1DEX's config account, the same for every pool.
pub const ONEDEX_CONFIG: Pubkey = Pubkey::from_str_const("5nmAbnjJfW1skrPvYjLTBNdhoKzJfznnbvDcM8G2U7Ki");
/// The owner of 1DEX's protocol fee accounts: the program's PDA `["token_auth_pda_seed"]`. A fee
/// account is this owner's associated token account of the mint (SPL Token).
pub const ONEDEX_FEE_OWNER: Pubkey = Pubkey::from_str_const("ATowQwFzdJBJ9VFSfoNKmuB8GiSeo8foM5vRriwmKmFB");

/// Accounts for Prism's 1DEX market (market 35).
///
/// Side A is the pool's token 0, side B its token 1. Prism trades two-token
/// pools at equal weights on SPL Token only; it leaves out other pools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OneDexAccounts {
    pub pool: Pubkey,
    /// Pool data offset 8; the PDA `[pool, "pool_auth_pda_seed"]` of the program.
    pub pool_authority: Pubkey,
    /// Pool data offset 121: the pool authority's token account of token 0.
    pub vault_a: Pubkey,
    /// Pool data offset 201: of token 1.
    pub vault_b: Pubkey,
    /// [`ONEDEX_FEE_OWNER`]'s associated token account of token 0.
    pub fee_account_a: Pubkey,
    /// [`ONEDEX_FEE_OWNER`]'s associated token account of token 1.
    pub fee_account_b: Pubkey,
}

pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: OneDexAccounts) {
    push_w(out, accounts.pool);
    push_ro(out, accounts.pool_authority);
    push_w(out, accounts.vault_a);
    push_w(out, accounts.vault_b);
    push_w(out, accounts.fee_account_a);
    push_w(out, accounts.fee_account_b);
    push_ro(out, ONEDEX_CONFIG);
    push_ro(out, ONEDEX);
}

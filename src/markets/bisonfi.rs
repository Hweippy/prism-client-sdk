use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::{
    constants::{SPL_ATA_PROGRAM, SPL_TOKEN_2022, SYSTEM_PROGRAM, SYSVAR_INSTRUCTIONS},
    PROGRAM_ID,
};

use super::{push_ro, push_w};

pub const BISONFI: Pubkey = Pubkey::from_str_const("BiSoNHVpsVZW2F7rx2eQ59yQwKxzU5NvBcmKshCSUypi");
pub const BISONFI_TRAILING_ACCOUNT: Pubkey =
    Pubkey::from_str_const("J1to1yufRnoWn81KYg1XkTWzmKjnYSnmE2VY8DGUJ9Qv");
/// The DFlow aggregator, market 34's route to BisonFi.
pub const DFLOW: Pubkey = Pubkey::from_str_const("DF1ow4tspfHX9JwWJsAb9epbkA8hmpSEAtxXy1V27QBH");
/// DFlow's event authority: BisonFi accepts it as the caller's signer.
pub const DFLOW_EVENT_AUTHORITY: Pubkey =
    Pubkey::from_str_const("8xeaWCsJYxRoudEZGJWURdfrtFhLYZz9b4iHJnW5tb3d");
/// BisonFi's tick feed, read by its DFlow swap (every live pool names the same feed).
pub const BISONFI_TICK_FEED: Pubkey =
    Pubkey::from_str_const("4cG31VNF9TzFinNc7BmnjhFvGjxkY3sCETVMtMgbrhPs");

/// Accounts for Prism's BisonFi market adapter.
///
/// Prism trades both directions with this shape; the slice keeps vault A then
/// vault B for either direction. Pools with a Token-2022 mint are left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BisonFiAccounts {
    pub pool: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
}

pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: BisonFiAccounts) {
    push_w(out, accounts.pool);
    push_w(out, accounts.vault_a);
    push_w(out, accounts.vault_b);
    push_ro(out, SYSVAR_INSTRUCTIONS);
    push_ro(out, BISONFI_TRAILING_ACCOUNT);
    push_ro(out, BISONFI);
    push_ro(out, PROGRAM_ID);
}

/// Accounts for Prism's BisonFi market through DFlow (market 34).
///
/// The same pools as [`BisonFiAccounts`]: the slice adds the tick feed, DFlow,
/// its event authority and the programs DFlow takes, and names no vote
/// account. Pools with a Token-2022 mint are left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BisonFiDflowAccounts {
    pub pool: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
}

pub(super) fn append_dflow(out: &mut Vec<AccountMeta>, accounts: BisonFiDflowAccounts) {
    push_w(out, accounts.pool);
    push_w(out, accounts.vault_a);
    push_w(out, accounts.vault_b);
    push_ro(out, BISONFI_TICK_FEED);
    push_ro(out, BISONFI);
    push_ro(out, DFLOW);
    push_ro(out, DFLOW_EVENT_AUTHORITY);
    push_ro(out, SYSVAR_INSTRUCTIONS);
    push_ro(out, SPL_ATA_PROGRAM);
    push_ro(out, SPL_TOKEN_2022);
    push_ro(out, SYSTEM_PROGRAM);
}

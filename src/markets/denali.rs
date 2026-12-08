//! Denali, market ID 37.
//!
//! A market maker's pool: one pool per pair of mints, priced by an oracle
//! account that the maker rewrites about every slot. Side A is the pool's
//! first mint, side B its second (USDC on every pool live on 2026-12-08).
//!
//! The pool and the oracle are PDAs ([`pool_address`], [`oracle_address`]);
//! the mints and the vaults are fields of the pool account
//! ([`DenaliPool::decode`]). The decoder takes bytes the caller fetched; it
//! performs no RPC call, and the caller checks that the account is owned by
//! [`DENALI`].

use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::BuildError;

use super::{push_ro, push_w};

/// The Denali program (market 37).
pub const DENALI: Pubkey = Pubkey::from_str_const("DNL1tgEj3nJovHw9jtyCCQD3arssCJzkmpDizknwzey4");
/// The program that owns Denali's oracle accounts.
pub const DENALI_ORACLE_PROGRAM: Pubkey = Pubkey::from_str_const("DZNTS5ujuiyx1mazqCPdYPzEyE2VrTPPb6QbqBUftJbY");
/// Denali's config account, the same for every pool.
pub const DENALI_CONFIG: Pubkey = Pubkey::from_str_const("46TF9vo4oqnLuY7LrueQybyJoLsgMeauUhTHFYfcgFyJ");
/// Denali's event authority: the program's PDA `["__event_authority"]`.
pub const DENALI_EVENT_AUTHORITY: Pubkey = Pubkey::from_str_const("3uT9abA5xgW3a499E4Qq5b19Dhy7jMmWFBEkcrW4twXd");

const MARKET: &str = "Denali";

/// Pool account size and discriminator.
pub const POOL_SIZE: usize = 517;
pub const POOL_DISCRIMINATOR: [u8; 8] = [0xdb, 0xbe, 0xd5, 0x37, 0x00, 0xe3, 0xc6, 0x9a];

const OFF_MINT_A: usize = 72;
const OFF_MINT_B: usize = 104;
const OFF_VAULT_A: usize = 136;
const OFF_VAULT_B: usize = 168;

/// Accounts for Prism's Denali market (market 37).
///
/// The slice carries no token program: Prism reads both from the instruction
/// prefix. Side A may be SPL Token or Token-2022; Prism leaves out a pool
/// whose side B is a Token-2022 mint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DenaliAccounts {
    /// The PDA `["market", mint_a, mint_b]` of the program ([`pool_address`]).
    pub pool: Pubkey,
    /// Pool data offset 72.
    pub mint_a: Pubkey,
    /// Pool data offset 104.
    pub mint_b: Pubkey,
    /// Pool data offset 136.
    pub vault_a: Pubkey,
    /// Pool data offset 168.
    pub vault_b: Pubkey,
    /// The PDA `["oracle", pool]` of [`DENALI_ORACLE_PROGRAM`]
    /// ([`oracle_address`]). Denali's swap checks it; a wrong oracle fails the
    /// whole instruction.
    pub oracle: Pubkey,
}

/// The mints and vaults a pool account names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DenaliPool {
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
}

impl DenaliPool {
    /// Reads a pool account's data. Refuses another size or discriminator.
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() != POOL_SIZE || data.get(..8) != Some(&POOL_DISCRIMINATOR[..]) {
            return Err(BuildError::UnsupportedPoolState { market: MARKET, reason: "not a Denali pool account" });
        }
        let key = |at: usize| -> Result<Pubkey, BuildError> {
            let bytes: [u8; 32] = data
                .get(at..at + 32)
                .and_then(|slice| slice.try_into().ok())
                .ok_or(BuildError::UnsupportedPoolState { market: MARKET, reason: "pool account too short" })?;
            Ok(Pubkey::new_from_array(bytes))
        };
        Ok(Self { mint_a: key(OFF_MINT_A)?, mint_b: key(OFF_MINT_B)?, vault_a: key(OFF_VAULT_A)?, vault_b: key(OFF_VAULT_B)? })
    }

    /// The slice of the pool at `pool`, with its oracle derived.
    pub fn accounts(&self, pool: Pubkey) -> Result<DenaliAccounts, BuildError> {
        let oracle = oracle_address(&pool)
            .ok_or(BuildError::UnsupportedPoolState { market: MARKET, reason: "no oracle address for this pool" })?;
        Ok(DenaliAccounts { pool, mint_a: self.mint_a, mint_b: self.mint_b, vault_a: self.vault_a, vault_b: self.vault_b, oracle })
    }
}

/// The pool of a pair: the program's PDA `["market", mint_a, mint_b]`.
pub fn pool_address(mint_a: &Pubkey, mint_b: &Pubkey) -> Option<Pubkey> {
    Pubkey::try_find_program_address(&[b"market", mint_a.as_ref(), mint_b.as_ref()], &DENALI).map(|(address, _)| address)
}

/// A pool's oracle: the PDA `["oracle", pool]` of [`DENALI_ORACLE_PROGRAM`].
pub fn oracle_address(pool: &Pubkey) -> Option<Pubkey> {
    Pubkey::try_find_program_address(&[b"oracle", pool.as_ref()], &DENALI_ORACLE_PROGRAM).map(|(address, _)| address)
}

pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: DenaliAccounts) {
    push_w(out, accounts.pool);
    push_ro(out, accounts.mint_a);
    push_ro(out, accounts.mint_b);
    push_w(out, accounts.vault_a);
    push_w(out, accounts.vault_b);
    push_ro(out, accounts.oracle);
    push_ro(out, DENALI_CONFIG);
    push_ro(out, DENALI_EVENT_AUTHORITY);
    push_ro(out, DENALI);
}

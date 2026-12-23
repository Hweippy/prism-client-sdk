//! Hylo exchange, market ID 32: the levercoin pairs.
//!
//! A pair trades a collateral (side A) against its levercoin (side B) at an
//! oracle price: side A to B mints the levercoin, B to A redeems it. The LST
//! pair (jitoSOL) has the xSOL levercoin and the SOL/USD feed; an exo pair
//! (cbBTC, ZEC, ONyc, HYPE) has its own levercoin and feed.
//!
//! Every account of the slot is a program address, an associated token
//! account, or a key held by the `Hylo` account or the exo pair account, so
//! [`HyloAccounts::lst`] and [`HyloAccounts::exo`] derive the slot from the
//! collateral mint (and an exo pair's feed). Prism trades only the pairs in
//! [`TRADED_PAIRS`]; another pair is left out.

use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::{
    constants::{SPL_ATA_PROGRAM, SPL_TOKEN},
    BuildError,
};

use super::{push_ro, push_w};

pub const HYLO_EXCHANGE: Pubkey = Pubkey::from_str_const("HYEXCHtHkBagdStcJCp3xbbb9B7sdMdWXFNj6mdsG4hn");
/// The `Hylo` account, PDA `["hylo"]`.
pub const HYLO: Pubkey = Pubkey::from_str_const("9cd2sAfbBvKs4SX9YKo4dcjwP3TgTVQ8dT5koshGcDND");
/// PDA `["__event_authority"]`.
pub const HYLO_EVENT_AUTHORITY: Pubkey = Pubkey::from_str_const("4VzpNE51Be5vD5Yg8MC3z6TVHq5gGbLJptjv18QbD6WP");
/// The LST pairs' levercoin (`Hylo` account offset 0x88).
pub const XSOL_MINT: Pubkey = Pubkey::from_str_const("4sWNB8zGWHkh6UnmwiEtzNxL4XrN7uK9tosbESbJFfVs");
/// The LST pairs' Pyth feed (`Hylo` account offset 0x188).
pub const SOL_USD_FEED: Pubkey = Pubkey::from_str_const("7AviUf9nL62mcxNbQGKm4nKDQnPjswo6c5MX4D57HmyE");

pub const JITOSOL_MINT: Pubkey = Pubkey::from_str_const("J1toso1uCk3RLmjorhTtrVwY9HJ7X8V9yYac6Y7kGCPn");
pub const CBBTC_MINT: Pubkey = Pubkey::from_str_const("cbbtcf3aa214zXHbiAZQwf4122FBYbraNdFqgw4iMij");
pub const ZEC_MINT: Pubkey = Pubkey::from_str_const("A7bdiYdS5GjqGFtxf17ppRHtDKPkkRqbKtR27dxvQXaS");
pub const ONYC_MINT: Pubkey = Pubkey::from_str_const("5Y8NV33Vv7WbnLfq3zBcKSdYPrk7g2KoiQoe7M2tcxp5");
pub const HYPE_MINT: Pubkey = Pubkey::from_str_const("98sMhvDwXj1RQi5c5Mndm3vPe9cBqPrbLaufMXFNMh5g");

/// The collateral mints of the pairs Prism trades, with their class. Hylo's
/// levercoin instructions refuse every LST but jitoSOL (error 2012), so
/// hyloSOL is not one.
pub const TRADED_PAIRS: [(Pubkey, HyloPairKind); 5] = [
    (JITOSOL_MINT, HyloPairKind::Lst),
    (CBBTC_MINT, HyloPairKind::Exo),
    (ZEC_MINT, HyloPairKind::Exo),
    (ONYC_MINT, HyloPairKind::Exo),
    (HYPE_MINT, HyloPairKind::Exo),
];

/// Anchor discriminator and size of the exo pair account.
pub const EXO_PAIR_DISCRIMINATOR: [u8; 8] = [0xfb, 0xf4, 0x48, 0xb5, 0x28, 0x77, 0xe8, 0x30];
pub const EXO_PAIR_SIZE: usize = 405;
/// Anchor discriminator and size of the LST header account.
pub const LST_HEADER_DISCRIMINATOR: [u8; 8] = [0x7d, 0x87, 0xd9, 0x97, 0x7a, 0xca, 0x8a, 0x3b];
pub const LST_HEADER_SIZE: usize = 211;

const EXO_OFF_MINT: usize = 0x08;
const EXO_OFF_PRICE_FEED: usize = 0x2c;
const LST_OFF_MINT: usize = 0x08;

const MARKET: &str = "Hylo";

/// The collateral class of a levercoin pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HyloPairKind {
    /// A SOL LST: the pair state is the LST header, the levercoin xSOL.
    Lst,
    /// Exo collateral: the pair state is the exo pair, the levercoin its own.
    Exo,
}

/// Pool-specific accounts of a Hylo levercoin slot. Build it with
/// [`HyloAccounts::lst`] or [`HyloAccounts::exo`].
///
/// Every mint of a levercoin pair is an SPL Token mint, and the slice carries
/// SPL Token. Prism reads the user token accounts from the instruction prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HyloAccounts {
    pub kind: HyloPairKind,
    /// The LST header (PDA `["lst_header", mint]`) or the exo pair (PDA
    /// `["exo_pair", mint]`).
    pub pair_state: Pubkey,
    /// ATA of the vault authority for the collateral mint.
    pub collateral_vault: Pubkey,
    /// ATA of the fee authority for the collateral mint.
    pub fee_vault: Pubkey,
    pub collateral_mint: Pubkey,
    /// xSOL for an LST pair, PDA `["exo_levercoin", collateral]` for an exo
    /// pair.
    pub levercoin_mint: Pubkey,
    /// SOL/USD for an LST pair, the exo pair's own (offset 0x2c).
    pub price_feed: Pubkey,
    /// PDA `["vault_auth", mint]` (LST) or `["exo_vault_auth", mint]` (exo).
    pub vault_authority: Pubkey,
    /// PDA `["fee_auth", mint]`.
    pub fee_authority: Pubkey,
    /// PDA `["mint_auth", levercoin mint]`.
    pub levercoin_mint_authority: Pubkey,
}

impl HyloAccounts {
    /// The slot of the LST pair of `collateral_mint` (jitoSOL).
    pub fn lst(collateral_mint: Pubkey) -> Result<Self, BuildError> {
        Self::derive(HyloPairKind::Lst, collateral_mint, XSOL_MINT, SOL_USD_FEED)
    }

    /// The slot of the exo pair of `collateral_mint` (cbBTC, ZEC, ONyc,
    /// HYPE), with the pair's Pyth feed ([`HyloExoPair::price_feed`]).
    pub fn exo(collateral_mint: Pubkey, price_feed: Pubkey) -> Result<Self, BuildError> {
        Self::derive(HyloPairKind::Exo, collateral_mint, exo_levercoin_address(collateral_mint)?, price_feed)
    }

    /// The slot of a pair of [`TRADED_PAIRS`]. An exo pair needs its feed.
    /// `None` for a mint Prism does not trade.
    pub fn traded(collateral_mint: Pubkey, exo_price_feed: Pubkey) -> Option<Result<Self, BuildError>> {
        let (_, kind) = TRADED_PAIRS.iter().find(|(mint, _)| *mint == collateral_mint)?;
        Some(match kind {
            HyloPairKind::Lst => Self::lst(collateral_mint),
            HyloPairKind::Exo => Self::exo(collateral_mint, exo_price_feed),
        })
    }

    fn derive(kind: HyloPairKind, collateral_mint: Pubkey, levercoin_mint: Pubkey, price_feed: Pubkey) -> Result<Self, BuildError> {
        let (pair_seed, vault_seed): (&[u8], &[u8]) = match kind {
            HyloPairKind::Lst => (b"lst_header", b"vault_auth"),
            HyloPairKind::Exo => (b"exo_pair", b"exo_vault_auth"),
        };
        let vault_authority = pda(&[vault_seed, collateral_mint.as_ref()])?;
        let fee_authority = pda(&[b"fee_auth", collateral_mint.as_ref()])?;
        Ok(Self {
            kind,
            pair_state: pda(&[pair_seed, collateral_mint.as_ref()])?,
            collateral_vault: associated_token_address(vault_authority, collateral_mint)?,
            fee_vault: associated_token_address(fee_authority, collateral_mint)?,
            collateral_mint,
            levercoin_mint,
            price_feed,
            vault_authority,
            fee_authority,
            levercoin_mint_authority: pda(&[b"mint_auth", levercoin_mint.as_ref()])?,
        })
    }
}

/// The fields of an exo pair account a client needs to build its slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HyloExoPair {
    pub collateral_mint: Pubkey,
    pub price_feed: Pubkey,
}

impl HyloExoPair {
    /// Decodes an exo pair account's data. The caller checks that the account
    /// is owned by [`HYLO_EXCHANGE`].
    pub fn decode(data: &[u8]) -> Result<Self, BuildError> {
        if data.len() != EXO_PAIR_SIZE || data.get(..8) != Some(EXO_PAIR_DISCRIMINATOR.as_slice()) {
            return Err(BuildError::InvalidPoolData { market: MARKET });
        }
        Ok(Self {
            collateral_mint: read_pubkey(data, EXO_OFF_MINT)?,
            price_feed: read_pubkey(data, EXO_OFF_PRICE_FEED)?,
        })
    }

    /// The pair's slot.
    pub fn accounts(&self) -> Result<HyloAccounts, BuildError> {
        HyloAccounts::exo(self.collateral_mint, self.price_feed)
    }
}

/// The collateral mint of an LST header account. The caller checks that the
/// account is owned by [`HYLO_EXCHANGE`].
pub fn lst_header_mint(data: &[u8]) -> Result<Pubkey, BuildError> {
    if data.len() != LST_HEADER_SIZE || data.get(..8) != Some(LST_HEADER_DISCRIMINATOR.as_slice()) {
        return Err(BuildError::InvalidPoolData { market: MARKET });
    }
    read_pubkey(data, LST_OFF_MINT)
}

/// The exo levercoin PDA of a collateral: `["exo_levercoin", collateral]`.
pub fn exo_levercoin_address(collateral_mint: Pubkey) -> Result<Pubkey, BuildError> {
    pda(&[b"exo_levercoin", collateral_mint.as_ref()])
}

fn associated_token_address(owner: Pubkey, mint: Pubkey) -> Result<Pubkey, BuildError> {
    Pubkey::try_find_program_address(&[owner.as_ref(), SPL_TOKEN.as_ref(), mint.as_ref()], &SPL_ATA_PROGRAM)
        .map(|(address, _)| address)
        .ok_or(BuildError::AddressDerivationFailed { market: MARKET })
}

fn pda(seeds: &[&[u8]]) -> Result<Pubkey, BuildError> {
    Pubkey::try_find_program_address(seeds, &HYLO_EXCHANGE)
        .map(|(address, _)| address)
        .ok_or(BuildError::AddressDerivationFailed { market: MARKET })
}

fn read_pubkey(data: &[u8], offset: usize) -> Result<Pubkey, BuildError> {
    offset
        .checked_add(32)
        .and_then(|end| data.get(offset..end))
        .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())
        .map(Pubkey::new_from_array)
        .ok_or(BuildError::InvalidPoolData { market: MARKET })
}

/// The `Hylo` account is written only by an LST mint (its total SOL cache);
/// an exo slot passes it read-only so it does not write-lock the exchange's
/// global account. An exo swap writes its pair state (the volume limits), so a
/// read-only one fails the transaction (error 2000); an LST swap does not.
pub(super) fn append(out: &mut Vec<AccountMeta>, accounts: HyloAccounts) {
    match accounts.kind {
        HyloPairKind::Lst => {
            push_w(out, HYLO);
            push_ro(out, accounts.pair_state);
        }
        HyloPairKind::Exo => {
            push_ro(out, HYLO);
            push_w(out, accounts.pair_state);
        }
    }
    push_w(out, accounts.collateral_vault);
    push_w(out, accounts.fee_vault);
    push_ro(out, accounts.collateral_mint);
    push_w(out, accounts.levercoin_mint);
    push_ro(out, accounts.price_feed);
    push_ro(out, accounts.vault_authority);
    push_ro(out, accounts.fee_authority);
    push_ro(out, accounts.levercoin_mint_authority);
    push_ro(out, SPL_TOKEN);
    push_ro(out, HYLO_EVENT_AUTHORITY);
    push_ro(out, HYLO_EXCHANGE);
}

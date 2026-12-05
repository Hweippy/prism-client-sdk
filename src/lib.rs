//! Pure client-side instruction builder for Prism.
//!
//! This crate does not discover routes, fetch accounts, derive user token
//! accounts, create ATAs, choose lookup tables, build transactions, or submit
//! anything to Solana. Callers provide pool-specific account pubkeys through
//! typed market structs, and the SDK serializes those structs into Prism's
//! documented account order.
//!
//! Three markets derive their slice for the caller: from account data it
//! fetched for [`markets::meteora_dlmm_pro`] and [`markets::archer`], and from
//! the collateral mint for [`markets::hylo`].

mod constants;

pub mod markets;

use solana_instruction::{AccountMeta, Instruction};
use solana_pubkey::Pubkey;
use thiserror::Error;

use crate::{
    constants::{FLAG_FAIL_IF_NO_PROFIT, FLAG_FIXED_AMOUNT, FLAG_FLASHLOAN, FLAG_ORDERED_ROUTE},
    markets::MarketId,
    markets::MarketAccounts,
};

pub use constants::{
    FEE_ATA_USD1, FEE_ATA_USDT, FEE_OWNER, FIND_ARB_DISCRIMINATOR, PROGRAM_ID, SPL_ATA_PROGRAM, SPL_TOKEN, SPL_TOKEN_2022, USDC_MINT,
    USD1_MINT, USDT_MINT, VAULT_ATA_USDC, VAULT_ATA_WSOL, VAULT_AUTH, WSOL_MINT,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MintAccount {
    /// Token mint address.
    pub mint: Pubkey,
    /// Token program that owns the mint (SPL Token or Token-2022).
    pub token_program: Pubkey,
    /// Signer-owned token account for this mint; supplied by the caller.
    pub user_ata: Pubkey,
}

/// Extra fee destination must be an initialized, writable base-mint token account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtraFee {
    /// Initialized base-mint token account receiving the extra fee.
    pub token_account: Pubkey,
    /// 1..=8999; combined with Prism's configured 1000 bps, remains below 100%.
    pub bps: u16,
}

/// Required account inputs and execution settings for a Prism FindArb instruction.
/// Use [`Self::new`] for default settings, then override individual public fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindArbParams {
    /// Transaction signer and owner of the supplied user token accounts; required.
    pub signer: Pubkey,
    /// Base mint, its token program, and the signer's base token account; required.
    pub base: MintAccount,
    /// Borrow from Prism's base vault; defaults to true. Supported for WSOL/USDC only.
    pub flashloan: bool,
    /// Fail when no profitable execution occurs; defaults to true.
    pub fail_if_no_profit: bool,
    /// Use all supplied pools as an ordered 2..=5-hop route; defaults to false.
    /// Skips on-chain route discovery and candidate selection, but still optimizes
    /// the input amount and enforces profit checks. Prism validates pool connectivity
    /// and a simple cycle back to the base mint on-chain. Autosizing applies as for
    /// an unordered menu.
    pub ordered_route: bool,
    /// Run the ordered route at exactly this input amount, in `base.mint` atomic units;
    /// defaults to None. Prism then does no route discovery, no sizing and no quote: it
    /// swaps this amount through the pools in order and reverts the transaction unless the
    /// realized profit clears `min_profit_base_units`. Requires `ordered_route` and
    /// `fail_if_no_profit`, a nonzero amount, and only the markets of
    /// [`FIXED_AMOUNT_MARKETS`]. `max_dynamic_walk_steps` and `prism_cu_budget` are unused.
    /// The caller chooses bin and tick arrays that cover the amount: a swap that needs
    /// liquidity past the accounts sent fails and reverts the transaction.
    pub fixed_amount: Option<u64>,
    /// Minimum realized profit floor in `base.mint` atomic units; defaults to 0.
    ///
    /// For WSOL this is native lamports. For USDC/USDT/USD1 this is 6-decimal
    /// token units, so callers must convert any native SOL tip into base units
    /// before building the instruction.
    pub min_profit_base_units: u64,
    /// Manual walk horizon; defaults to 20.
    /// With autosizing off, the total bin, tick or book-level steps across the
    /// route. With autosizing on, it does not set the depth; keep it nonzero,
    /// since Manifest pools read past their top book levels only when it is.
    pub max_dynamic_walk_steps: u8,
    /// Compute-unit allowance for Prism alone; defaults to None (autosizing disabled).
    /// Some(0) also encodes the disabled wire value.
    ///
    /// This is a caller assertion, not the transaction compute-unit limit or
    /// Prism's actual remaining compute units. A nonzero value sizes the walk of
    /// every route, unordered or ordered, 2 to 5 hops, from this allowance.
    pub prism_cu_budget: Option<u32>,
    /// Optional additive fee on the same realized profit basis as Prism; defaults to None.
    pub extra_fee: Option<ExtraFee>,
    /// Non-base mint accounts for target/bridge tokens; required, nonempty, and unique by mint.
    pub route_mints: Vec<MintAccount>,
    /// Pool menu from which Prism selects a route; required and nonempty.
    /// With `ordered_route`, supply exactly 2..=5 pools in execution order, forming
    /// BASE -> ... -> BASE without repeated pools or intermediate mints.
    /// The SDK preserves this order; connectivity is checked by Prism on-chain.
    pub pools: Vec<MarketAccounts>,
}

impl FindArbParams {
    /// Creates parameters from the four required account inputs.
    ///
    /// Defaults: flashloan and fail_if_no_profit enabled, zero minimum profit,
    /// unordered route discovery, 20 manual walk steps, no autosizing
    /// budget, and no extra fee.
    /// Disable flashloan for USDT/USD1 bases. Validation occurs when calling
    /// [`build_find_arb_instruction`], not in this constructor.
    pub fn new(
        signer: Pubkey,
        base: MintAccount,
        route_mints: Vec<MintAccount>,
        pools: Vec<MarketAccounts>,
    ) -> Self {
        Self {
            signer,
            base,
            flashloan: true,
            fail_if_no_profit: true,
            ordered_route: false,
            fixed_amount: None,
            min_profit_base_units: 0,
            max_dynamic_walk_steps: 20,
            prism_cu_budget: None,
            extra_fee: None,
            route_mints,
            pools,
        }
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    #[error("unsupported Prism base mint {0}")]
    UnsupportedBaseMint(Pubkey),
    #[error("unsupported Prism flashloan base mint {0}")]
    UnsupportedFlashloanBaseMint(Pubkey),
    #[error("route mint count does not fit find_arb wire format ({0})")]
    RouteMintCountOverflow(usize),
    #[error("missing route mints")]
    MissingRouteMints,
    #[error("route mint duplicates base mint {0}")]
    BaseMintInRouteMints(Pubkey),
    #[error("duplicate route mint {0}")]
    DuplicateRouteMint(Pubkey),
    #[error("pool count does not fit find_arb wire format ({0})")]
    PoolCountOverflow(usize),
    #[error("missing pools")]
    MissingPools,
    #[error("ordered route requires 2 to 5 pools ({0})")]
    InvalidOrderedRoutePoolCount(usize),
    #[error("fixed amount requires ordered_route and fail_if_no_profit")]
    FixedAmountRequiresOrderedRouteAndFloor,
    #[error("fixed amount must be nonzero")]
    ZeroFixedAmount,
    #[error("market id {0} does not support a fixed amount")]
    FixedAmountUnsupportedMarket(u8),
    #[error("unsupported market id {0}")]
    UnsupportedMarketId(u8),
    #[error("unsupported token program {token_program} for {market}")]
    UnsupportedMarketTokenProgram {
        market: &'static str,
        token_program: Pubkey,
    },
    #[error(
        "unsupported token-program pairing for {market}: left/a={token_program_a}, right/b={token_program_b}"
    )]
    UnsupportedMarketTokenProgramPair {
        market: &'static str,
        token_program_a: Pubkey,
        token_program_b: Pubkey,
    },
    #[error("invalid {market} pool account data")]
    InvalidPoolData { market: &'static str },
    #[error("{market} pool is not tradable through Prism: {reason}")]
    UnsupportedPoolState {
        market: &'static str,
        reason: &'static str,
    },
    #[error("no program address for a {market} account")]
    AddressDerivationFailed { market: &'static str },
    #[error("extra fee must be between 1 and 8999 bps")]
    InvalidExtraFeeBps,
    #[error("extra fee token account aliases a settlement account")]
    InvalidExtraFeeAccount,
}

/// The markets a fixed-amount route ([`FindArbParams::fixed_amount`]) may hold: Raydium V4,
/// Raydium CP, Raydium CLMM (+ Token-2022), Orca Whirlpool (+ Token-2022), Meteora DAMM v2,
/// PancakeSwap (+ Token-2022), Meteora DLMM, Manifest, Pump AMM v2, Meteora DLMM Pro, BisonFi
/// through DFlow.
pub const FIXED_AMOUNT_MARKETS: [MarketId; 14] = [
    MarketId::RaydiumV4,
    MarketId::RaydiumCp,
    MarketId::RaydiumClmm,
    MarketId::OrcaWhirlpool,
    MarketId::MeteoraDammV2,
    MarketId::Pancakeswap,
    MarketId::MeteoraDlmm,
    MarketId::RaydiumClmmT22,
    MarketId::PancakeswapT22,
    MarketId::OrcaWhirlpoolT22,
    MarketId::Manifest,
    MarketId::PumpfunAmmV2,
    MarketId::MeteoraDlmmPro,
    MarketId::BisonFiDflow,
];

/// Builds a Prism arbitrage instruction using the FindArb wire format (discriminator 13).
///
/// Set [`FindArbParams::ordered_route`] to encode flag bit 3 and use the supplied
/// pool order. The SDK checks the 2..=5 pool count; it does not fetch pool state
/// or validate route connectivity. Account slices and market IDs retain caller order.
pub fn build_find_arb_instruction(params: FindArbParams) -> Result<Instruction, BuildError> {
    let fee_recipient_ata = prism_fee_recipient_ata(params.base.mint, params.base.token_program)?;
    if let Some(extra) = params.extra_fee {
        if extra.bps == 0 || extra.bps >= 9000 {
            return Err(BuildError::InvalidExtraFeeBps);
        }
        let protocol_destination = if params.flashloan {
            prism_flashloan_vault_accounts(params.base.mint)?.0
        } else {
            fee_recipient_ata
        };
        if extra.token_account == params.base.user_ata
            || extra.token_account == protocol_destination
        {
            return Err(BuildError::InvalidExtraFeeAccount);
        }
    }
    validate_route_mints(params.base.mint, &params.route_mints)?;
    if params.pools.is_empty() {
        return Err(BuildError::MissingPools);
    }
    if params.ordered_route && !(2..=5).contains(&params.pools.len()) {
        return Err(BuildError::InvalidOrderedRoutePoolCount(params.pools.len()));
    }
    if let Some(amount) = params.fixed_amount {
        if !params.ordered_route || !params.fail_if_no_profit {
            return Err(BuildError::FixedAmountRequiresOrderedRouteAndFloor);
        }
        if amount == 0 {
            return Err(BuildError::ZeroFixedAmount);
        }
    }
    let num_mints = u8::try_from(params.route_mints.len())
        .map_err(|_| BuildError::RouteMintCountOverflow(params.route_mints.len()))?;
    let num_pools = u8::try_from(params.pools.len())
        .map_err(|_| BuildError::PoolCountOverflow(params.pools.len()))?;
    let resolved_pools = params
        .pools
        .iter()
        .copied()
        .map(MarketAccounts::resolve)
        .collect::<Result<Vec<_>, _>>()?;

    if params.fixed_amount.is_some() {
        if let Some(pool) = resolved_pools.iter().find(|pool| !FIXED_AMOUNT_MARKETS.contains(&pool.market_id())) {
            return Err(BuildError::FixedAmountUnsupportedMarket(pool.market_id().as_u8()));
        }
    }

    let mut data = Vec::with_capacity(
        17 + usize::from(params.extra_fee.is_some()) * 2
            + usize::from(params.fixed_amount.is_some()) * 8
            + resolved_pools.len(),
    );
    data.push(FIND_ARB_DISCRIMINATOR);
    data.push(flags(params.flashloan, params.fail_if_no_profit)
        | if params.extra_fee.is_some() { 0x04 } else { 0 }
        | if params.ordered_route { FLAG_ORDERED_ROUTE } else { 0 }
        | if params.fixed_amount.is_some() { FLAG_FIXED_AMOUNT } else { 0 });
    data.push(params.max_dynamic_walk_steps);
    data.push(num_mints);
    data.push(num_pools);
    data.extend_from_slice(&params.min_profit_base_units.to_le_bytes());
    data.extend_from_slice(&params.prism_cu_budget.unwrap_or(0).to_le_bytes());
    if let Some(extra) = params.extra_fee {
        data.extend_from_slice(&extra.bps.to_le_bytes());
    }
    if let Some(amount) = params.fixed_amount {
        data.extend_from_slice(&amount.to_le_bytes());
    }
    for pool in &resolved_pools {
        data.push(pool.market_id().as_u8());
    }

    let pool_account_count: usize = resolved_pools.iter().map(|pool| pool.account_count()).sum();
    let mut accounts = Vec::with_capacity(
        5 + usize::from(params.flashloan) + usize::from(params.extra_fee.is_some())
            + params.route_mints.len() * 2 + pool_account_count,
    );
    accounts.push(AccountMeta::new(params.signer, true));
    accounts.push(AccountMeta::new(params.base.user_ata, false));
    accounts.push(AccountMeta::new_readonly(params.base.mint, false));
    accounts.push(AccountMeta::new_readonly(params.base.token_program, false));
    if params.flashloan {
        let (vault_ata, vault_auth) = prism_flashloan_vault_accounts(params.base.mint)?;
        accounts.push(AccountMeta::new(vault_ata, false));
        accounts.push(AccountMeta::new_readonly(vault_auth, false));
    } else {
        accounts.push(AccountMeta::new(fee_recipient_ata, false));
    }

    if let Some(extra) = params.extra_fee {
        accounts.push(AccountMeta::new(extra.token_account, false));
    }

    for mint in &params.route_mints {
        accounts.push(AccountMeta::new_readonly(mint.token_program, false));
        accounts.push(AccountMeta::new(mint.user_ata, false));
    }

    for pool in resolved_pools {
        pool.append_account_metas(&mut accounts);
    }

    Ok(Instruction {
        program_id: PROGRAM_ID,
        accounts,
        data,
    })
}

fn validate_route_mints(base_mint: Pubkey, route_mints: &[MintAccount]) -> Result<(), BuildError> {
    if route_mints.is_empty() {
        return Err(BuildError::MissingRouteMints);
    }
    for (index, mint) in route_mints.iter().enumerate() {
        if mint.mint == base_mint {
            return Err(BuildError::BaseMintInRouteMints(mint.mint));
        }
        if route_mints[..index]
            .iter()
            .any(|existing| existing.mint == mint.mint)
        {
            return Err(BuildError::DuplicateRouteMint(mint.mint));
        }
    }

    Ok(())
}

pub fn prism_flashloan_vault_accounts(base_mint: Pubkey) -> Result<(Pubkey, Pubkey), BuildError> {
    if base_mint == WSOL_MINT {
        Ok((VAULT_ATA_WSOL, VAULT_AUTH))
    } else if base_mint == USDC_MINT {
        Ok((VAULT_ATA_USDC, VAULT_AUTH))
    } else {
        Err(BuildError::UnsupportedFlashloanBaseMint(base_mint))
    }
}

pub fn prism_base_mint_supported(base_mint: Pubkey) -> bool {
    base_mint == WSOL_MINT
        || base_mint == USDC_MINT
        || base_mint == USDT_MINT
        || base_mint == USD1_MINT
}

pub fn prism_fee_recipient_ata(
    base_mint: Pubkey,
    base_token_program: Pubkey,
) -> Result<Pubkey, BuildError> {
    if base_token_program != SPL_TOKEN {
        return Err(BuildError::UnsupportedBaseMint(base_mint));
    }
    if base_mint == WSOL_MINT {
        Ok(VAULT_ATA_WSOL)
    } else if base_mint == USDC_MINT {
        Ok(VAULT_ATA_USDC)
    } else if base_mint == USDT_MINT {
        Ok(FEE_ATA_USDT)
    } else if base_mint == USD1_MINT {
        Ok(FEE_ATA_USD1)
    } else {
        Err(BuildError::UnsupportedBaseMint(base_mint))
    }
}

pub fn associated_token_address(owner: Pubkey, mint: Pubkey, token_program: Pubkey) -> Pubkey {
    Pubkey::derive_program_address(
        &[owner.as_ref(), token_program.as_ref(), mint.as_ref()],
        &SPL_ATA_PROGRAM,
    )
    .expect("associated token address PDA derivation must succeed")
    .0
}

fn flags(flashloan: bool, fail_if_no_profit: bool) -> u8 {
    let mut out = 0;
    if flashloan {
        out |= FLAG_FLASHLOAN;
    }
    if fail_if_no_profit {
        out |= FLAG_FAIL_IF_NO_PROFIT;
    }
    out
}

#[cfg(all(test, prism_local_tests))]
mod tests;

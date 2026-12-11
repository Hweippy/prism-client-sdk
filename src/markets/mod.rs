use solana_instruction::AccountMeta;
use solana_pubkey::Pubkey;

use crate::{
    constants::{SPL_MEMO, SPL_TOKEN, SPL_TOKEN_2022},
    BuildError,
};

pub mod alphaq;
pub mod archer;
pub mod bisonfi;
pub mod byreal;
pub mod denali;
pub mod deriverse;
pub mod fusion;
pub mod futarchy;
pub mod goonfi;
pub mod humidifi;
pub mod hylo;
pub mod manifest;
pub mod meteora;
pub mod meteora_dlmm_pro;
pub mod onedex;
pub mod orca;
pub mod pancakeswap;
pub mod pumpfun;
pub mod raydium;
pub mod scorch;
pub mod solfi;
pub mod tessera;
pub mod token_swap;
pub mod zerofi;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MarketId {
    RaydiumV4 = 0,
    RaydiumCp = 1,
    RaydiumClmm = 2,
    OrcaWhirlpool = 3,
    MeteoraDammV2 = 5,
    MeteoraPools = 6,
    PumpfunAmm = 7,
    PumpfunAmmV2 = 30,
    MeteoraDlmmPro = 31,
    Hylo = 32,
    Archer = 33,
    BisonFiDflow = 34,
    OneDex = 35,
    Scorch = 36,
    Denali = 37,
    Deriverse = 38,
    SplTokenSwap = 39,
    OrcaTokenSwapV1 = 40,
    OrcaTokenSwapV2 = 41,
    Pancakeswap = 8,
    MeteoraDlmm = 9,
    RaydiumClmmT22 = 10,
    PancakeswapT22 = 11,
    OrcaWhirlpoolT22 = 12,
    ByrealClmm = 13,
    ByrealClmmT22 = 14,
    ByrealDynamic = 29,
    HumidifiSwapV2 = 15,
    HumidifiSwap = 16,
    Manifest = 17,
    AlphaQ = 18,
    AlphaQT22 = 19,
    GoonfiV2 = 20,
    SolfiV2 = 21,
    FutarchySpot = 22,
    Fusion = 23,
    BisonFi = 24,
    Tessera = 25,
    ZeroFi = 26,
    GoonfiV2T22 = 28,
}

impl MarketId {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Markets Prism trades on its fixed-amount route only (flag `0x10`): it
    /// has no quote for them, so a sized route skips such a pool, and a sized
    /// menu that holds one beside other pools fails with `Custom(5007)`.
    pub const fn fixed_amount_only(self) -> bool {
        matches!(self, Self::SplTokenSwap | Self::OrcaTokenSwapV1 | Self::OrcaTokenSwapV2)
    }

    /// Deprecated source-compatibility alias for the old DLMM Token-2022
    /// name. It intentionally resolves to the single Swap2 wire ID (9); the
    /// legacy ID 4 is not part of this SDK's public wire-ID set anymore.
    #[deprecated(note = "use MarketId::MeteoraDlmm; both names resolve to wire ID 9")]
    #[allow(non_upper_case_globals)]
    pub const MeteoraDlmmT22: Self = Self::MeteoraDlmm;

    pub const fn name(self) -> &'static str {
        match self {
            Self::RaydiumV4 => "RaydiumV4",
            Self::RaydiumCp => "RaydiumCp",
            Self::RaydiumClmm => "RaydiumClmm",
            Self::OrcaWhirlpool => "OrcaWhirlpool",
            Self::MeteoraDlmm => "MeteoraDlmm",
            Self::MeteoraDammV2 => "MeteoraDammV2",
            Self::MeteoraPools => "MeteoraPools",
            Self::PumpfunAmm => "PumpfunAmm",
            Self::PumpfunAmmV2 => "PumpfunAmmV2",
            Self::MeteoraDlmmPro => "MeteoraDlmmPro",
            Self::Hylo => "Hylo",
            Self::Archer => "Archer",
            Self::BisonFiDflow => "BisonFiDflow",
            Self::OneDex => "OneDex",
            Self::Scorch => "Scorch",
            Self::Denali => "Denali",
            Self::Deriverse => "Deriverse",
            Self::SplTokenSwap => "SplTokenSwap",
            Self::OrcaTokenSwapV1 => "OrcaTokenSwapV1",
            Self::OrcaTokenSwapV2 => "OrcaTokenSwapV2",
            Self::Pancakeswap => "Pancakeswap",
            Self::RaydiumClmmT22 => "RaydiumClmmT22",
            Self::PancakeswapT22 => "PancakeswapT22",
            Self::OrcaWhirlpoolT22 => "OrcaWhirlpoolT22",
            Self::ByrealClmm => "ByrealClmm",
            Self::ByrealClmmT22 => "ByrealClmmT22",
            Self::ByrealDynamic => "ByrealDynamic",
            Self::HumidifiSwapV2 => "HumidifiSwapV2",
            Self::HumidifiSwap => "HumidifiSwap",
            Self::Manifest => "Manifest",
            Self::AlphaQ => "AlphaQ",
            Self::AlphaQT22 => "AlphaQT22",
            Self::GoonfiV2 => "GoonfiV2",
            Self::SolfiV2 => "SolfiV2",
            Self::FutarchySpot => "FutarchySpot",
            Self::Fusion => "Fusion",
            Self::BisonFi => "BisonFi",
            Self::Tessera => "Tessera",
            Self::ZeroFi => "ZeroFi",
            Self::GoonfiV2T22 => "GoonfiV2T22",
        }
    }
}

impl TryFrom<u8> for MarketId {
    type Error = BuildError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::RaydiumV4),
            1 => Ok(Self::RaydiumCp),
            2 => Ok(Self::RaydiumClmm),
            3 => Ok(Self::OrcaWhirlpool),
            5 => Ok(Self::MeteoraDammV2),
            6 => Ok(Self::MeteoraPools),
            7 => Ok(Self::PumpfunAmm),
            30 => Ok(Self::PumpfunAmmV2),
            31 => Ok(Self::MeteoraDlmmPro),
            32 => Ok(Self::Hylo),
            33 => Ok(Self::Archer),
            34 => Ok(Self::BisonFiDflow),
            35 => Ok(Self::OneDex),
            36 => Ok(Self::Scorch),
            37 => Ok(Self::Denali),
            38 => Ok(Self::Deriverse),
            39 => Ok(Self::SplTokenSwap),
            40 => Ok(Self::OrcaTokenSwapV1),
            41 => Ok(Self::OrcaTokenSwapV2),
            8 => Ok(Self::Pancakeswap),
            9 => Ok(Self::MeteoraDlmm),
            10 => Ok(Self::RaydiumClmmT22),
            11 => Ok(Self::PancakeswapT22),
            12 => Ok(Self::OrcaWhirlpoolT22),
            13 => Ok(Self::ByrealClmm),
            14 => Ok(Self::ByrealClmmT22),
            29 => Ok(Self::ByrealDynamic),
            15 => Ok(Self::HumidifiSwapV2),
            16 => Ok(Self::HumidifiSwap),
            17 => Ok(Self::Manifest),
            18 => Ok(Self::AlphaQ),
            19 => Ok(Self::AlphaQT22),
            20 => Ok(Self::GoonfiV2),
            21 => Ok(Self::SolfiV2),
            22 => Ok(Self::FutarchySpot),
            23 => Ok(Self::Fusion),
            24 => Ok(Self::BisonFi),
            25 => Ok(Self::Tessera),
            26 => Ok(Self::ZeroFi),
            28 => Ok(Self::GoonfiV2T22),
            other => Err(BuildError::UnsupportedMarketId(other)),
        }
    }
}

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarketAccounts {
    RaydiumV4(raydium::RaydiumV4Accounts),
    RaydiumCp(raydium::RaydiumCpAccounts),
    RaydiumClmm(raydium::RaydiumClmmAccounts),
    OrcaWhirlpool(orca::OrcaWhirlpoolAccounts),
    MeteoraDlmm(meteora::MeteoraDlmmAccounts),
    MeteoraDammV2(meteora::MeteoraDammV2Accounts),
    MeteoraPools(meteora::MeteoraPoolsAccounts),
    PumpfunAmm(pumpfun::PumpfunAmmAccounts),
    PumpfunAmmV2(pumpfun::PumpfunAmmV2Accounts),
    MeteoraDlmmPro(meteora_dlmm_pro::MeteoraDlmmProAccounts),
    Hylo(hylo::HyloAccounts),
    Archer(archer::ArcherAccounts),
    /// BisonFi through the DFlow aggregator (market 34): no vote account, so
    /// a transaction with this leg can ride a Jito bundle.
    BisonFiDflow(bisonfi::BisonFiDflowAccounts),
    /// 1DEX (market 35): two-token pools at equal weights, SPL Token.
    OneDex(onedex::OneDexAccounts),
    /// Scorch through DFlow (market 36): an exchange priced by its makers' oracle account.
    Scorch(scorch::ScorchAccounts),
    /// Denali (market 37): a market maker's pool priced by its oracle account.
    Denali(denali::DenaliAccounts),
    /// Deriverse (market 38): a spot instrument, one pool and one order book.
    Deriverse(deriverse::DeriverseAccounts),
    /// SPL Token Swap (market 39): fixed-amount route only.
    SplTokenSwap(token_swap::TokenSwapAccounts),
    /// Orca Token Swap v1 (market 40): fixed-amount route only.
    OrcaTokenSwapV1(token_swap::TokenSwapAccounts),
    /// Orca Token Swap v2 (market 41): fixed-amount route only.
    OrcaTokenSwapV2(token_swap::TokenSwapAccounts),
    Pancakeswap(pancakeswap::PancakeswapAccounts),
    #[deprecated(
        note = "use MeteoraDlmm; this alias emits wire ID 9 and the Swap2 layout"
    )]
    MeteoraDlmmT22(meteora::MeteoraDlmmAccounts),
    #[deprecated(
        note = "legacy forced-T22 alias without token-program fields; use RaydiumClmm for checked automatic selection"
    )]
    RaydiumClmmT22(raydium::RaydiumClmmT22Accounts),
    #[deprecated(
        note = "legacy forced-T22 alias without token-program fields; use Pancakeswap for checked automatic selection"
    )]
    PancakeswapT22(pancakeswap::PancakeswapT22Accounts),
    #[deprecated(
        note = "use OrcaWhirlpool; the SDK selects OrcaWhirlpoolT22 automatically from the token programs"
    )]
    OrcaWhirlpoolT22(orca::OrcaWhirlpoolT22Accounts),
    ByrealClmm(byreal::ByrealClmmAccounts),
    ByrealDynamic(byreal::ByrealDynamicAccounts),
    #[deprecated(
        note = "legacy forced-T22 alias without token-program fields; use ByrealClmm for checked automatic selection"
    )]
    ByrealClmmT22(byreal::ByrealClmmT22Accounts),
    HumidifiSwapV2(humidifi::HumidifiSwapV2Accounts),
    HumidifiSwap(humidifi::HumidifiSwapAccounts),
    Manifest(manifest::ManifestAccounts),
    AlphaQ(alphaq::AlphaQAccounts),
    #[deprecated(
        note = "use AlphaQ; the SDK selects AlphaQT22 automatically from the token programs"
    )]
    AlphaQT22(alphaq::AlphaQAccounts),
    GoonfiV2(goonfi::GoonfiV2Accounts),
    SolfiV2(solfi::SolfiV2Accounts),
    FutarchySpot(futarchy::FutarchySpotAccounts),
    Fusion(fusion::FusionAccounts),
    BisonFi(bisonfi::BisonFiAccounts),
    Tessera(tessera::TesseraAccounts),
    ZeroFi(zerofi::ZeroFiAccounts),
    #[deprecated(
        note = "use GoonfiV2; the SDK selects GoonfiV2T22 automatically from the token programs"
    )]
    GoonfiV2T22(goonfi::GoonfiV2Accounts),
}

#[allow(deprecated)]
impl MarketAccounts {
    /// Resolves the on-chain wire market ID after validating every token
    /// program field carried by this market variant.
    pub fn try_market_id(self) -> Result<MarketId, BuildError> {
        Ok(self.resolve()?.market_id())
    }

    /// Resolves the emitted remaining-account count through the same checked
    /// path used by the instruction builder.
    pub fn try_account_count(self) -> Result<usize, BuildError> {
        Ok(self.resolve()?.account_count())
    }

    #[cfg(all(test, prism_local_tests))]
    pub(crate) fn try_append_account_metas(self, out: &mut Vec<AccountMeta>) -> Result<(), BuildError> {
        self.resolve()?.append_account_metas(out);
        Ok(())
    }

    pub(crate) fn resolve(self) -> Result<ResolvedMarketAccounts, BuildError> {
        let market_id = match self {
            Self::RaydiumV4(_) => MarketId::RaydiumV4,
            Self::RaydiumCp(_) => MarketId::RaydiumCp,
            Self::RaydiumClmm(accounts) => paired_market_id(
                "RaydiumClmm",
                accounts.token_program_0,
                accounts.token_program_1,
                MarketId::RaydiumClmm,
                MarketId::RaydiumClmmT22,
            )?,
            Self::OrcaWhirlpool(accounts) => paired_market_id(
                "OrcaWhirlpool",
                accounts.token_program_a,
                accounts.token_program_b,
                MarketId::OrcaWhirlpool,
                MarketId::OrcaWhirlpoolT22,
            )?,
            Self::MeteoraDlmm(accounts) => required_swap2_market_id(
                "MeteoraDlmm",
                accounts.token_x_program,
                accounts.token_y_program,
                MarketId::MeteoraDlmm,
            )?,
            Self::MeteoraDlmmT22(accounts) => required_swap2_market_id(
                "MeteoraDlmmT22",
                accounts.token_x_program,
                accounts.token_y_program,
                MarketId::MeteoraDlmm,
            )?,
            Self::MeteoraDammV2(_) => MarketId::MeteoraDammV2,
            Self::MeteoraPools(_) => MarketId::MeteoraPools,
            Self::PumpfunAmm(_) => MarketId::PumpfunAmm,
            Self::PumpfunAmmV2(accounts) => required_swap2_market_id(
                "PumpfunAmmV2",
                accounts.base_token_program,
                accounts.quote_token_program,
                MarketId::PumpfunAmmV2,
            )?,
            // The slice carries no token program: Prism reads both from the
            // instruction prefix.
            Self::MeteoraDlmmPro(_) => MarketId::MeteoraDlmmPro,
            // Same as DLMM Pro: both token programs come from the prefix.
            Self::Archer(_) => MarketId::Archer,
            Self::BisonFiDflow(_) => MarketId::BisonFiDflow,
            Self::OneDex(_) => MarketId::OneDex,
            // Both mints must be SPL Token; the token program comes from the prefix.
            Self::Scorch(_) => MarketId::Scorch,
            // Both token programs come from the prefix.
            Self::Denali(_) => MarketId::Denali,
            // Both token programs come from the prefix.
            Self::Deriverse(_) => MarketId::Deriverse,
            // SPL Token on both sides; the token program comes from the prefix.
            Self::SplTokenSwap(_) => MarketId::SplTokenSwap,
            Self::OrcaTokenSwapV1(_) => MarketId::OrcaTokenSwapV1,
            Self::OrcaTokenSwapV2(_) => MarketId::OrcaTokenSwapV2,
            // Every levercoin pair is SPL Token; the slice carries the program.
            Self::Hylo(_) => MarketId::Hylo,
            Self::Pancakeswap(accounts) => paired_market_id(
                "Pancakeswap",
                accounts.token_program_0,
                accounts.token_program_1,
                MarketId::Pancakeswap,
                MarketId::PancakeswapT22,
            )?,
            // These three legacy structs predate token-program fields. They
            // remain forced-T22 compatibility aliases because there is no
            // input the SDK can validate without changing their public shape.
            Self::RaydiumClmmT22(_) => MarketId::RaydiumClmmT22,
            Self::PancakeswapT22(_) => MarketId::PancakeswapT22,
            Self::OrcaWhirlpoolT22(accounts) => required_t22_market_id(
                "OrcaWhirlpoolT22",
                accounts.token_program_a,
                accounts.token_program_b,
                MarketId::OrcaWhirlpoolT22,
            )?,
            Self::ByrealClmm(accounts) => paired_market_id(
                "ByrealClmm",
                accounts.token_program_0,
                accounts.token_program_1,
                MarketId::ByrealClmm,
                MarketId::ByrealClmmT22,
            )?,
            Self::ByrealDynamic(accounts) => required_swap2_market_id(
                "ByrealDynamic",
                accounts.clmm.token_program_0,
                accounts.clmm.token_program_1,
                MarketId::ByrealDynamic,
            )?,
            Self::ByrealClmmT22(_) => MarketId::ByrealClmmT22,
            Self::HumidifiSwapV2(_) => MarketId::HumidifiSwapV2,
            Self::HumidifiSwap(_) => MarketId::HumidifiSwap,
            Self::Manifest(_) => MarketId::Manifest,
            Self::AlphaQ(accounts) => {
                alphaq_market_id(accounts.token_program_left, accounts.token_program_right)?
            }
            Self::AlphaQT22(accounts) => alphaq_t22_market_id(
                accounts.token_program_left,
                accounts.token_program_right,
            )?,
            Self::GoonfiV2(accounts) => paired_market_id(
                "GoonfiV2",
                accounts.token_program_a,
                accounts.token_program_b,
                MarketId::GoonfiV2,
                MarketId::GoonfiV2T22,
            )?,
            Self::SolfiV2(_) => MarketId::SolfiV2,
            Self::FutarchySpot(_) => MarketId::FutarchySpot,
            Self::Fusion(_) => MarketId::Fusion,
            Self::BisonFi(_) => MarketId::BisonFi,
            Self::Tessera(_) => MarketId::Tessera,
            Self::ZeroFi(_) => MarketId::ZeroFi,
            Self::GoonfiV2T22(accounts) => required_t22_market_id(
                "GoonfiV2T22",
                accounts.token_program_a,
                accounts.token_program_b,
                MarketId::GoonfiV2T22,
            )?,
        };
        Ok(ResolvedMarketAccounts { accounts: self, market_id })
    }

    fn append_account_metas_for_market(self, out: &mut Vec<AccountMeta>, market_id: MarketId) {
        match self {
            Self::RaydiumV4(accounts) => raydium::append_v4(out, accounts),
            Self::RaydiumCp(accounts) => raydium::append_cp(out, accounts),
            Self::RaydiumClmm(accounts) => {
                if market_id == MarketId::RaydiumClmmT22 {
                    raydium::append_clmm_t22_auto(out, accounts);
                } else {
                    raydium::append_clmm(out, accounts);
                }
            }
            Self::OrcaWhirlpool(accounts) => {
                if market_id == MarketId::OrcaWhirlpoolT22 {
                    orca::append_whirlpool_t22_auto(out, accounts);
                } else {
                    orca::append_whirlpool(out, accounts);
                }
            }
            Self::MeteoraDlmm(accounts) => meteora::append_dlmm(out, accounts),
            Self::MeteoraDlmmT22(accounts) => meteora::append_dlmm(out, accounts),
            Self::MeteoraDammV2(accounts) => meteora::append_damm_v2(out, accounts),
            Self::MeteoraPools(accounts) => meteora::append_pools(out, accounts),
            Self::PumpfunAmm(accounts) => pumpfun::append_amm(out, accounts),
            Self::PumpfunAmmV2(accounts) => pumpfun::append_amm_v2(out, accounts),
            Self::MeteoraDlmmPro(accounts) => meteora_dlmm_pro::append(out, accounts),
            Self::Archer(accounts) => archer::append(out, accounts),
            Self::BisonFiDflow(accounts) => bisonfi::append_dflow(out, accounts),
            Self::OneDex(accounts) => onedex::append(out, accounts),
            Self::Scorch(accounts) => scorch::append(out, accounts),
            Self::Denali(accounts) => denali::append(out, accounts),
            Self::Deriverse(accounts) => deriverse::append(out, accounts),
            Self::SplTokenSwap(accounts) => token_swap::append(out, accounts, token_swap::SPL_TOKEN_SWAP),
            Self::OrcaTokenSwapV1(accounts) => token_swap::append(out, accounts, token_swap::ORCA_TOKEN_SWAP_V1),
            Self::OrcaTokenSwapV2(accounts) => token_swap::append(out, accounts, token_swap::ORCA_TOKEN_SWAP_V2),
            Self::Hylo(accounts) => hylo::append(out, accounts),
            Self::Pancakeswap(accounts) => {
                if market_id == MarketId::PancakeswapT22 {
                    pancakeswap::append_t22_auto(out, accounts);
                } else {
                    pancakeswap::append(out, accounts);
                }
            }
            Self::RaydiumClmmT22(accounts) => raydium::append_clmm_t22(out, accounts),
            Self::PancakeswapT22(accounts) => pancakeswap::append_t22(out, accounts),
            Self::OrcaWhirlpoolT22(accounts) => orca::append_whirlpool_t22(out, accounts),
            Self::ByrealClmm(accounts) => {
                if market_id == MarketId::ByrealClmmT22 {
                    byreal::append_clmm_t22_auto(out, accounts);
                } else {
                    byreal::append_clmm(out, accounts);
                }
            }
            Self::ByrealClmmT22(accounts) => byreal::append_clmm_t22(out, accounts),
            Self::ByrealDynamic(accounts) => byreal::append_dynamic(out, accounts),
            Self::HumidifiSwapV2(accounts) => humidifi::append_swap_v2(out, accounts),
            Self::HumidifiSwap(accounts) => humidifi::append_swap(out, accounts),
            Self::Manifest(accounts) => manifest::append(out, accounts),
            Self::AlphaQ(accounts) => alphaq::append(out, accounts, market_id == MarketId::AlphaQT22),
            Self::AlphaQT22(accounts) => alphaq::append(out, accounts, true),
            Self::GoonfiV2(accounts) => {
                if market_id == MarketId::GoonfiV2T22 {
                    goonfi::append_v2_t22(out, accounts);
                } else {
                    goonfi::append_v2(out, accounts);
                }
            }
            Self::SolfiV2(accounts) => solfi::append_v2(out, accounts),
            Self::FutarchySpot(accounts) => futarchy::append_spot(out, accounts),
            Self::Fusion(accounts) => fusion::append(out, accounts),
            Self::BisonFi(accounts) => bisonfi::append(out, accounts),
            Self::Tessera(accounts) => tessera::append(out, accounts),
            Self::ZeroFi(accounts) => zerofi::append(out, accounts),
            Self::GoonfiV2T22(accounts) => goonfi::append_v2_t22(out, accounts),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResolvedMarketAccounts {
    accounts: MarketAccounts,
    market_id: MarketId,
}

impl ResolvedMarketAccounts {
    pub(crate) const fn market_id(self) -> MarketId {
        self.market_id
    }

    pub(crate) fn account_count(self) -> usize {
        account_count_for_market(self.market_id)
    }

    pub(crate) fn append_account_metas(self, out: &mut Vec<AccountMeta>) {
        self.accounts.append_account_metas_for_market(out, self.market_id);
    }
}

fn account_count_for_market(market_id: MarketId) -> usize {
    match market_id {
        MarketId::RaydiumV4 => 5,
        MarketId::RaydiumCp => 9,
        MarketId::RaydiumClmm => 11,
        MarketId::OrcaWhirlpool => 9,
        MarketId::MeteoraDlmm => 16,
        MarketId::MeteoraDammV2 => 11,
        MarketId::MeteoraPools => 14,
        MarketId::PumpfunAmm => 24,
        MarketId::PumpfunAmmV2 => 17,
        MarketId::MeteoraDlmmPro => 14,
        MarketId::Hylo => 13,
        MarketId::Archer => 10,
        MarketId::BisonFiDflow => 11,
        MarketId::OneDex => 8,
        MarketId::Scorch => 17,
        MarketId::Denali => 9,
        MarketId::Deriverse => 13,
        MarketId::SplTokenSwap | MarketId::OrcaTokenSwapV1 | MarketId::OrcaTokenSwapV2 => 7,
        MarketId::Pancakeswap => 11,
        MarketId::RaydiumClmmT22 => 15,
        MarketId::PancakeswapT22 => 15,
        MarketId::OrcaWhirlpoolT22 => 13,
        MarketId::ByrealClmm => 11,
        MarketId::ByrealClmmT22 => 15,
        MarketId::ByrealDynamic => 17,
        MarketId::HumidifiSwapV2 => 10,
        MarketId::HumidifiSwap => 7,
        MarketId::Manifest => 7,
        MarketId::AlphaQ => 9,
        MarketId::AlphaQT22 => 10,
        MarketId::GoonfiV2 => 10,
        MarketId::SolfiV2 => 11,
        MarketId::FutarchySpot => 5,
        MarketId::Fusion => 14,
        MarketId::BisonFi => 7,
        MarketId::Tessera => 10,
        MarketId::ZeroFi => 10,
        MarketId::GoonfiV2T22 => 11,
    }
}

fn auto_market_id(program_a: Pubkey, program_b: Pubkey, spl: MarketId, t22: MarketId) -> MarketId {
    if program_a == SPL_TOKEN_2022 || program_b == SPL_TOKEN_2022 {
        t22
    } else {
        spl
    }
}

fn paired_market_id(
    market: &'static str,
    program_a: Pubkey,
    program_b: Pubkey,
    spl: MarketId,
    t22: MarketId,
) -> Result<MarketId, BuildError> {
    validate_token_program(market, program_a)?;
    validate_token_program(market, program_b)?;
    Ok(auto_market_id(program_a, program_b, spl, t22))
}

fn required_t22_market_id(
    market: &'static str,
    program_a: Pubkey,
    program_b: Pubkey,
    t22: MarketId,
) -> Result<MarketId, BuildError> {
    validate_token_program(market, program_a)?;
    validate_token_program(market, program_b)?;
    if program_a == SPL_TOKEN_2022 || program_b == SPL_TOKEN_2022 {
        Ok(t22)
    } else {
        Err(BuildError::UnsupportedMarketTokenProgramPair {
            market,
            token_program_a: program_a,
            token_program_b: program_b,
        })
    }
}

fn required_swap2_market_id(
    market: &'static str,
    program_a: Pubkey,
    program_b: Pubkey,
    swap2: MarketId,
) -> Result<MarketId, BuildError> {
    validate_token_program(market, program_a)?;
    validate_token_program(market, program_b)?;
    Ok(swap2)
}

fn alphaq_market_id(program_left: Pubkey, program_right: Pubkey) -> Result<MarketId, BuildError> {
    validate_token_program("AlphaQ", program_left)?;
    validate_token_program("AlphaQ", program_right)?;
    match (program_left, program_right) {
        (SPL_TOKEN, SPL_TOKEN) => Ok(MarketId::AlphaQ),
        (SPL_TOKEN_2022, SPL_TOKEN) => Ok(MarketId::AlphaQT22),
        _ => Err(BuildError::UnsupportedMarketTokenProgramPair {
            market: "AlphaQ",
            token_program_a: program_left,
            token_program_b: program_right,
        }),
    }
}

fn alphaq_t22_market_id(program_left: Pubkey, program_right: Pubkey) -> Result<MarketId, BuildError> {
    validate_token_program("AlphaQT22", program_left)?;
    validate_token_program("AlphaQT22", program_right)?;
    if program_left == SPL_TOKEN_2022 && program_right == SPL_TOKEN {
        Ok(MarketId::AlphaQT22)
    } else {
        Err(BuildError::UnsupportedMarketTokenProgramPair {
            market: "AlphaQT22",
            token_program_a: program_left,
            token_program_b: program_right,
        })
    }
}

fn validate_token_program(market: &'static str, token_program: Pubkey) -> Result<(), BuildError> {
    if token_program == SPL_TOKEN || token_program == SPL_TOKEN_2022 {
        Ok(())
    } else {
        Err(BuildError::UnsupportedMarketTokenProgram { market, token_program })
    }
}

fn push_w(out: &mut Vec<AccountMeta>, key: Pubkey) {
    out.push(AccountMeta::new(key, false));
}

fn push_ro(out: &mut Vec<AccountMeta>, key: Pubkey) {
    out.push(AccountMeta::new_readonly(key, false));
}

/// The current tick-array slot. The DEX program id placeholder is emitted
/// read-only: Prism leaves it out of the swap CPI, and a writable program id
/// would write-lock the DEX program and conflict with every other swap on it.
fn push_tick_array_cur(out: &mut Vec<AccountMeta>, tick_array_cur: Pubkey, program: Pubkey) {
    if tick_array_cur == program {
        push_ro(out, tick_array_cur);
    } else {
        push_w(out, tick_array_cur);
    }
}

#[allow(clippy::too_many_arguments)]
fn append_clmm_base(
    out: &mut Vec<AccountMeta>,
    pool_state: Pubkey,
    amm_config: Pubkey,
    token_vault_0: Pubkey,
    token_vault_1: Pubkey,
    observation_state: Pubkey,
    program: Pubkey,
    tick_array_bitmap_ext: Pubkey,
    tick_array_prev: Pubkey,
    tick_array_cur: Pubkey,
    tick_array_next: Pubkey,
) {
    push_ro(out, amm_config);
    push_w(out, pool_state);
    push_w(out, token_vault_0);
    push_w(out, token_vault_1);
    push_w(out, observation_state);
    push_ro(out, SPL_TOKEN);
    push_ro(out, program);
    push_w(out, tick_array_bitmap_ext);
    push_w(out, tick_array_prev);
    push_tick_array_cur(out, tick_array_cur, program);
    push_w(out, tick_array_next);
}

#[allow(clippy::too_many_arguments)]
fn append_clmm_t22_base(
    out: &mut Vec<AccountMeta>,
    pool_state: Pubkey,
    amm_config: Pubkey,
    token_vault_0: Pubkey,
    token_vault_1: Pubkey,
    observation_state: Pubkey,
    token_mint_0: Pubkey,
    token_mint_1: Pubkey,
    program: Pubkey,
    tick_array_bitmap_ext: Pubkey,
    tick_array_prev: Pubkey,
    tick_array_cur: Pubkey,
    tick_array_next: Pubkey,
) {
    push_ro(out, amm_config);
    push_w(out, pool_state);
    push_w(out, token_vault_0);
    push_w(out, token_vault_1);
    push_w(out, observation_state);
    push_ro(out, SPL_TOKEN);
    push_ro(out, SPL_TOKEN_2022);
    push_ro(out, SPL_MEMO);
    push_ro(out, token_mint_0);
    push_ro(out, token_mint_1);
    push_ro(out, program);
    push_w(out, tick_array_bitmap_ext);
    push_w(out, tick_array_prev);
    push_tick_array_cur(out, tick_array_cur, program);
    push_w(out, tick_array_next);
}

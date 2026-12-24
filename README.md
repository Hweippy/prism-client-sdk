# prism-client-sdk

Self-contained Rust builders for Prism `find_arb` instructions with CU-based walk sizing.

Prism is an on-chain Solana arbitrage execution program with a just-in-time routing engine. Callers submit a pool menu plus the required market accounts in a fully specified instruction; at execution time, Prism reads those supplied pools on-chain, finds an executable route across them, automatically chooses the swap input amount to maximize value for the submitted arb opportunity, and executes it through the supported DEX programs. The live program is [`Prism8hsRo6Ww5jiN5Zeh3YDPLZHqHduCPSAV7JF7qv`](https://solscan.io/account/Prism8hsRo6Ww5jiN5Zeh3YDPLZHqHduCPSAV7JF7qv). Use `find_arb` for budget-based walk sizing with optional manual control.

The SDK exposes one arbitrage builder, `build_find_arb_instruction(FindArbParams)`, which emits the FindArb wire format (discriminator 13). The versioned builders and parameter types have been removed; existing callers must migrate to these names. Manual sizing, autosizing, and ordered routes use the same entry point.

`FindArbParams::new(signer, base, route_mints, pools)` requires the account inputs and initializes the execution settings. Callers can override individual settings before building the instruction.

```rust
let mut params = FindArbParams::new(signer, base, route_mints, pools);
params.prism_cu_budget = Some(300_000);
let ix = build_find_arb_instruction(params)?;
```

<img width="600" height="150" alt="image" src="https://github.com/user-attachments/assets/be89d44a-f0c2-4b20-9573-dfe07a691a23" />

This crate is intentionally narrow. Callers must provide every account pubkey from their own indexer, parser, cache, or configuration. The SDK does not fetch accounts, discover pools, create ATAs, infer markets, send transactions, choose lookup tables, manage compute budget, or validate account-lock limits. Three markets are the exception: for [Meteora DLMM Pro](#meteora-dlmm-pro-market-31) the SDK decodes the pool account bytes the caller fetched and derives the whole slice from them, tick arrays included; for [Archer](#archer-market-33) it decodes the market, its maker registry and its books, and chooses the books; for [Hylo](#hylo-market-32) it derives the slice from the collateral mint.

## Contents

- [Supported Programs](#supported-programs)
- [Route Shape](#route-shape)
- [Pools Prism Leaves Out](#pools-prism-leaves-out)
- [Arguments and Defaults](#arguments-and-defaults)
- [Rust Examples](#rust-examples)
- [Instruction Data](#instruction-data)
- [Settlement Accounts](#settlement-accounts)
- [Account Prefix](#account-prefix)
- [Market IDs](#market-ids)
- [Market Accounts](#market-accounts)
- [Emitted Pool Slices](#emitted-pool-slices)
- [Common On-chain Errors](#common-on-chain-errors)
- [Build Errors](#build-errors)

## Supported Programs

| DEX | Program ID |
| --- | --- |
| [Raydium v4](#raydium-v4) | [`675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`](https://solscan.io/account/675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8) |
| [Raydium CP](#raydium-cp) | [`CPMMoo8L3F4NbTegBCKVNunggL7H1ZpdTHKxQB5qKP1C`](https://solscan.io/account/CPMMoo8L3F4NbTegBCKVNunggL7H1ZpdTHKxQB5qKP1C) |
| [Raydium CLMM](#clmm-base) | [`CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK`](https://solscan.io/account/CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK) |
| [Whirlpool](#orca-whirlpool) | [`whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc`](https://solscan.io/account/whirLbMiicVdio4qvUfM5KAg6Ct8VwpYzGff3uctyCc) |
| [Meteora DLMM](#meteora-dlmm) | [`LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo`](https://solscan.io/account/LBUZKhRxPF3XUpBCjp4YzTKgLccjZhTSDM9YuVaPwxo) |
| [Meteora DAMM V2](#meteora-damm-v2) | [`cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG`](https://solscan.io/account/cpamdpZCGKUy5JxQXB4dcpGPiikHawvSWAd6mEn1sGG) |
| [Meteora Pools](#meteora-pools) | [`Eo7WjKq67rjJQSZxS6z3YkapzY3eMj6Xy8X5EQVn5UaB`](https://solscan.io/account/Eo7WjKq67rjJQSZxS6z3YkapzY3eMj6Xy8X5EQVn5UaB) |
| [Meteora DLMM Pro](#meteora-dlmm-pro-market-31) | [`dPro1D5wiqnGMH8vMDG23jh35btTHoWdyqXjqkqxe8n`](https://solscan.io/account/dPro1D5wiqnGMH8vMDG23jh35btTHoWdyqXjqkqxe8n) |
| [Hylo](#hylo-market-32) | [`HYEXCHtHkBagdStcJCp3xbbb9B7sdMdWXFNj6mdsG4hn`](https://solscan.io/account/HYEXCHtHkBagdStcJCp3xbbb9B7sdMdWXFNj6mdsG4hn) |
| [Archer](#archer-market-33) | [`Archer8kgiavM61GyusMzaaS2ft5sALtNsD1HxkUPMhy`](https://solscan.io/account/Archer8kgiavM61GyusMzaaS2ft5sALtNsD1HxkUPMhy) |
| [Pump bonding curve](#pump-bonding-curve-market-42) (fixed-amount routes only) | [`6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P`](https://solscan.io/account/6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P) |
| Pumpfun AMM ([v1](#pumpfun-amm), [v2](#pumpfun-amm-v2)) | [`pAMMBay6oceH9fJKBRHGP5D4bD4sWpmSwMn52FMfXEA`](https://solscan.io/account/pAMMBay6oceH9fJKBRHGP5D4bD4sWpmSwMn52FMfXEA) |
| [PancakeSwap](#clmm-base) | [`HpNfyc2Saw7RKkQd8nEL4khUcuPhQ7WwY1B2qjx8jxFq`](https://solscan.io/account/HpNfyc2Saw7RKkQd8nEL4khUcuPhQ7WwY1B2qjx8jxFq) |
| [Byreal](#clmm-base) | [`REALQqNEomY6cQGZJUGwywTBD2UmDT32rZcNnfxQ5N2`](https://solscan.io/account/REALQqNEomY6cQGZJUGwywTBD2UmDT32rZcNnfxQ5N2) |
| [Humidifi](#humidifi-swap-v2) | [`9H6tua7jkLhdm3w8BvgpTn5LZNU7g4ZynDmCiNN3q6Rp`](https://solscan.io/account/9H6tua7jkLhdm3w8BvgpTn5LZNU7g4ZynDmCiNN3q6Rp) |
| [Manifest](#manifest) | [`MNFSTqtC93rEfYHB6hF82sKdZpUDFWkViLByLd1k1Ms`](https://solscan.io/account/MNFSTqtC93rEfYHB6hF82sKdZpUDFWkViLByLd1k1Ms) |
| [AlphaQ](#alphaq) | [`ALPHAQmeA7bjrVuccPsYPiCvsi428SNwte66Srvs4pHA`](https://solscan.io/account/ALPHAQmeA7bjrVuccPsYPiCvsi428SNwte66Srvs4pHA) |
| [GoonFi v2 (SPL Token / Token-2022)](#goonfi-v2) | [`goonuddtQRrWqqn5nFyczVKaie28f3kDkHWkHtURSLE`](https://solscan.io/account/goonuddtQRrWqqn5nFyczVKaie28f3kDkHWkHtURSLE) |
| [SolFi v2](#solfi-v2) | [`SV2EYYJyRz2YhfXwXnhNAevDEui5Q6yrfyo13WtupPF`](https://solscan.io/account/SV2EYYJyRz2YhfXwXnhNAevDEui5Q6yrfyo13WtupPF) |
| [Futarchy](#futarchy-spot) | [`FUTARELBfJfQ8RDGhg1wdhddq1odMAJUePHFuBYfUxKq`](https://solscan.io/account/FUTARELBfJfQ8RDGhg1wdhddq1odMAJUePHFuBYfUxKq) |
| [Fusion](#fusion) | [`fUSioN9YKKSa3CUC2YUc4tPkHJ5Y6XW1yz8y6F7qWz9`](https://solscan.io/account/fUSioN9YKKSa3CUC2YUc4tPkHJ5Y6XW1yz8y6F7qWz9) |
| BisonFi ([direct](#bisonfi), [through DFlow](#bisonfi-through-dflow-market-34)) | [`BiSoNHVpsVZW2F7rx2eQ59yQwKxzU5NvBcmKshCSUypi`](https://solscan.io/account/BiSoNHVpsVZW2F7rx2eQ59yQwKxzU5NvBcmKshCSUypi) |
| [Tessera](#tessera) | [`TessVdML9pBGgG9yGks7o4HewRaXVAMuoVj4x83GLQH`](https://solscan.io/account/TessVdML9pBGgG9yGks7o4HewRaXVAMuoVj4x83GLQH) |
| [ZeroFi](#zerofi) | [`ZERor4xhbUycZ6gb9ntrhqscUcZmAbQDjEAtCf4hbZY`](https://solscan.io/account/ZERor4xhbUycZ6gb9ntrhqscUcZmAbQDjEAtCf4hbZY) |
| [1DEX](#1dex-market-35) | [`DEXYosS6oEGvk8uCDayvwEZz4qEyDJRf9nFgYCaqPMTm`](https://solscan.io/account/DEXYosS6oEGvk8uCDayvwEZz4qEyDJRf9nFgYCaqPMTm) |
| [Scorch through DFlow](#scorch-market-36) | [`SCoRcH8c2dpjvcJD6FiPbCSQyQgu3PcUAWj2Xxx3mqn`](https://solscan.io/account/SCoRcH8c2dpjvcJD6FiPbCSQyQgu3PcUAWj2Xxx3mqn) |
| [Denali](#denali-market-37) | [`DNL1tgEj3nJovHw9jtyCCQD3arssCJzkmpDizknwzey4`](https://solscan.io/account/DNL1tgEj3nJovHw9jtyCCQD3arssCJzkmpDizknwzey4) |
| [Deriverse](#deriverse-market-38) | [`DRVSpZ2YUYYKgZP8XtLhAGtT1zYSCKzeHfb4DgRnrgqD`](https://solscan.io/account/DRVSpZ2YUYYKgZP8XtLhAGtT1zYSCKzeHfb4DgRnrgqD) |
| [SPL Token Swap](#token-swap-family-markets-39-to-41) | [`SwaPpA9LAaLfeLi3a68M4DjnLqgtticKg6CnyNwgAC8`](https://solscan.io/account/SwaPpA9LAaLfeLi3a68M4DjnLqgtticKg6CnyNwgAC8) |
| [Orca Token Swap v1](#token-swap-family-markets-39-to-41) | [`DjVE6JNiYqPL2QXyCUUh8rNjHrbz9hXHNYt99MQ59qw1`](https://solscan.io/account/DjVE6JNiYqPL2QXyCUUh8rNjHrbz9hXHNYt99MQ59qw1) |
| [Orca Token Swap v2](#token-swap-family-markets-39-to-41) | [`9W959DqEETiGZocYWCQPaJ6sBmUzgfxXfqGeTEdp3aQP`](https://solscan.io/account/9W959DqEETiGZocYWCQPaJ6sBmUzgfxXfqGeTEdp3aQP) |

## Route Shape

Prism discovers routes of 2 to 5 hops from an unordered pool menu by default. Set `ordered_route = true` to submit an exact route of 2–5 swap legs instead.

The `base` mint and `route_mints` fields have the same meaning in both routing modes. `base` is the cycle's base token, and `route_mints` contains every non-base mint the submitted pool graph may touch. For a 2-hop route, that is usually one target mint. For a 3-hop route, include both non-base mints in the triangle; for a 4- or 5-hop route, all three or four of its non-base mints.

With the default `ordered_route = false`, `pools` is an unordered pool menu. Prism reads each pool's endpoint mints on-chain, builds the candidate graph, and chooses the executable route order itself. Pools that touch `base` can become direct edges for 2-hop routes, and the first or last edge of a longer route. Pools that do not touch `base`, but connect two submitted `route_mints`, can become the middle edges of a 3- to 5-hop route. Submitting bridge pools for possible longer routes does not disable 2-hop evaluation; Prism evaluates direct 2-hop candidates from the same pool menu when matching base-touching pools are present. The order of `pools` only controls instruction serialization; it does not force route execution order.

### Pools Prism Leaves Out

In an unordered menu, Prism leaves out a pool it cannot trade or price exactly and scouts the rest of the menu; the log shows `skip pool` with the pool's slot, market ID and reason code. On an ordered route the same pool ends the attempt: a pool-state error fails the instruction, and an untradable pool reads as no profit. Prism leaves out:

- a paused pool, a Meteora Pools stable (depeg) pool, a Raydium v4 pool that cannot swap, a pool configuration the adapter does not support, and a HumidiFi pool version newer than Prism knows;
- a CLMM or Whirlpool pool with no initialized tick array in the swap direction, or a stale tick-array window;
- a Meteora DLMM Pro pool with swaps disabled, with an extension other than liquidity mining (such as activation access), with an initialized bitmap extension at a tick spacing under 7, or with range liquidity of 2^64 or more. `MeteoraDlmmProPool::accounts` refuses these before building;
- an Archer market that is paused, closed or frozen, that charges a positive maker fee or pays a maker rebate over its taker fee, or whose lot sizes break the program's lot-tick invariant. `ArcherMarket::accounts` refuses these before building;
- a Hylo pair outside the five levercoin pairs Prism trades (`hylo::TRADED_PAIRS`), a hyUSD (stablecoin) slice, and a pair closed both ways (a pause, a stale oracle or harvest, Depeg, an exo mint past its market cap with its redeem closed);
- a Token-2022 mint with an active transfer hook, `NonTransferable`, a paused mint, or an unsupported extension;
- a Token-2022 mint with an active transfer fee, except on Raydium CP, Meteora DAMM v2, Meteora DLMM, Raydium CLMM Token-2022, Orca Whirlpool Token-2022, Manifest, and Pumpfun AMM v2 on its quote mint, where Prism prices the fee. A pool on another market that touches a fee mint is left out too;
- a Pump bonding curve (market 42), which only a fixed-amount route trades;
- a Pumpfun AMM market 7 pool without cashback (use market 30), or a market 7 pool quoted in another mint than WSOL without its cashback account;
- a HumidiFi pool when the same instruction also names Tessera or BisonFi (market 24 or 34), since HumidiFi then prices the swap differently;
- a BisonFi pool with a Token-2022 mint, on either market;
- a 1DEX pool with a token count other than 2, weights that differ, a fee rate that is no multiple of 1e-6, or a vault not owned by SPL Token;
- a Scorch pair with a Token-2022 mint; whose oracle, pair config or an asset config is disabled; whose oracle time is more than 3 s from the clock, or whose price is older than a limit of the pair or of an asset, or not rewritten since the cluster's last restart; with more than 12 price rungs on a side, a per-class fee record or the ladder's mirror flag; or with an address more than 15 bump steps down its PDA search;
- a Denali pool that is paused (or the program's global pause), whose oracle is older than the pool's max age or not rewritten since the cluster's last restart, whose price is zero, or whose side B is a Token-2022 mint;
- a Deriverse instrument that is suspended or has expandable candles, that has a Token-2022 mint, whose book holds more than 32 price lines or 96 orders on a side, or that is closed both ways (no pool or book price inside the program's price bound).

On routes of 3 to 5 hops, Prism also leaves out these bridge or middle legs: a pool between two Token-2022 mints, except on Raydium CP, Meteora DAMM v2, Meteora DLMM, Meteora DLMM Pro, Raydium CLMM, Orca Whirlpool, Manifest and Pumpfun AMM v2; a HumidiFi or Byreal dynamic-fee bridge with a Token-2022 mint; and a Pumpfun AMM market 7 pool anywhere but the first or last leg. No Hylo pair touches a Prism base mint, so a Hylo pool is only ever a middle leg of a 3- to 5-hop route; two Hylo legs on one levercoin read no trade. On Archer, a Token-2022 quote mint, or a Token-2022 base with more extension entries than the tokenized-stock mints carry (11), reads no trade.

## Arguments and Defaults

`FindArbParams::new(signer, base, route_mints, pools)` takes four required arguments. Optional settings below are initialized by the constructor and can be changed through the public fields before building the instruction.

| Argument | Type | Default | Meaning |
| --- | --- | --- | --- |
| `signer` | `Pubkey` | Required | Signer and owner of the supplied user token accounts. |
| `base` | `MintAccount` | Required | Base mint, token program, and signer's base token account. |
| `route_mints` | `Vec<MintAccount>` | Required | Nonempty list of unique non-base target/bridge mints and user token accounts. |
| `pools` | `Vec<MarketAccounts>` | Required | Nonempty pool menu; with `ordered_route = true`, 2–5 pools in execution order (up to 6 with `fixed_amount`). |
| `flashloan` | `bool` | `true` | Borrow from Prism's base vault. Disable for USDT/USD1; flashloans support WSOL/USDC only. |
| `ordered_route` | `bool` | `false` | Skip route discovery and candidate selection; validate and optimize the supplied route. Autosizing still applies. |
| `fixed_amount` | `Option<u64>` | `None` | Run the ordered route at exactly this input, in base-mint atomic units: no discovery, no sizing, no quote. See [Fixed-amount routes](#fixed-amount-routes). |
| `fail_if_no_profit` | `bool` | `true` | Fail when no profitable execution occurs. |
| `min_profit_base_units` | `u64` | `0` | Minimum realized profit in base-mint atomic units; does not automatically cover transaction fees or tips. |
| `max_dynamic_walk_steps` | `u8` | `20` | Manual walk horizon: total bin, tick or book-level steps across the route when autosizing is off. Keep it nonzero with autosizing too (see [Autosizing](#autosizing)). |
| `prism_cu_budget` | `Option<u32>` | `None` | Prism-only CU allowance; nonzero enables autosizing for every route, unordered or ordered, 2 to 5 hops. `None` or `Some(0)` selects the manual walk. |
| `extra_fee` | `Option<ExtraFee>` | `None` | Optional additive fee, separate from Prism's own fee. |

Each `MintAccount` requires `mint`, `token_program`, and `user_ata` (all `Pubkey`). When supplied, `ExtraFee` requires `token_account: Pubkey` (an initialized base-mint token account) and `bps: u16` (`1..=8999`). The constructor stores the inputs; `build_find_arb_instruction` performs SDK validation.

## Rust Examples

The SDK does no account discovery. With the required pubkeys in scope, put them into the typed parameters:

### FindArb instruction

```rust
use prism_client_sdk::{
    build_find_arb_instruction, FindArbParams, MintAccount,
    markets::{
        meteora::MeteoraDlmmAccounts,
        raydium::{RaydiumCpAccounts, RaydiumV4Accounts},
        MarketAccounts,
    },
};
use solana_pubkey::Pubkey;

const WSOL_MINT: Pubkey = Pubkey::from_str_const("So11111111111111111111111111111111111111112");
const USDC_MINT: Pubkey = Pubkey::from_str_const("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v");
const TRUMP_MINT: Pubkey = Pubkey::from_str_const("6p6xgHyF7AeE6TZkSmFsko444wqoP15icUSqi2jfGiPN");
const SPL_TOKEN: Pubkey = Pubkey::from_str_const("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");

let mut params = FindArbParams::new(
    signer,
    MintAccount {
        mint: WSOL_MINT,
        token_program: SPL_TOKEN,
        user_ata: wsol_user_ata,
    },
    vec![MintAccount {
        mint: USDC_MINT,
        token_program: SPL_TOKEN,
        user_ata: usdc_user_ata,
    }],
    vec![
        MarketAccounts::RaydiumV4(RaydiumV4Accounts {
            pool_state: Pubkey::from_str_const("58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2"),
            coin_vault: Pubkey::from_str_const("DQyrAcCrDXQ7NeoqGgDCZwBvWDcYmFCjSb9JtteuvPpz"),
            pc_vault: Pubkey::from_str_const("HLmqeL62xR1QoZ1HKKbXRrdN1p3phKpxRMb2VVopvBBz"),
        }),
        MarketAccounts::RaydiumCp(RaydiumCpAccounts {
            pool_state: Pubkey::from_str_const("47hq28mcL7q5GhBg7epyGF2dnuJd4MKFt8QhT7CzYUp4"),
            amm_config: Pubkey::from_str_const("BgxH5ifebqHDuiADWKhLjXGP5hWZeZLoCdmeWJLkRqLP"),
            token_0_vault: Pubkey::from_str_const("9tAoQUNB1wKnBSUyc6ukg2pWbeofZJVHxur2UaRBZNZc"),
            token_1_vault: Pubkey::from_str_const("BArWLNarRzS7N1GCwBjNgVnC4866c8oJNRqhb5axf6y4"),
            token_0_mint: WSOL_MINT,
            token_1_mint: USDC_MINT,
            observation_state: Pubkey::from_str_const("AwXcFysn5vntDyiGo9hXDhTMFSg2in7hxj8ED51oZgqo"),
        }),
    ],
);
params.min_profit_base_units = 10_000;
params.max_dynamic_walk_steps = 12;
let ix = build_find_arb_instruction(params)?;
```

This builds a two-pool menu for a 2-hop candidate. The SDK assembles the instruction; the caller chooses pools whose endpoint mints match `base` and `route_mints`.

To add a third-party fee on the same realized profit basis as Prism, set the following before calling `build_find_arb_instruction`, using an existing base-mint token account:

```rust
params.extra_fee = Some(prism_client_sdk::ExtraFee {
    token_account: fee_token_account,
    bps: 250, // 2.5%, in addition to Prism's fee
});
```

### Autosizing

Autosizing sizes the route's walk (DLMM bins, CLMM and Whirlpool ticks, order-book levels and other stepped liquidity) from the supplied CU allowance. Enable it before building the instruction:

```rust
params.prism_cu_budget = Some(320_000);
```

Autosizing is disabled by default. When enabled, it applies to every route Prism executes: unordered menus and ordered routes, 2 to 5 hops, on every supported market. Prism keeps its own running count of the compute it has used. Before each walk step, it checks that the step plus the work left to finish the transaction still fits the allowance, less a small internal headroom. When the next step does not fit, the walk ends and Prism trades the best amount found so far. The walk also ends when liquidity or the supplied tick, bin or book accounts run out. Constant-product legs are solved in closed form and take no walk steps.

The smallest walk always runs: Prism evaluates the first liquid step even when its estimate exceeds the allowance, so an allowance that is too small can still exceed the transaction's compute limit. The flashloan and an extra fee are charged against the same allowance.

With autosizing on, `max_dynamic_walk_steps` no longer sets the walk depth, but keep it at a nonzero value such as the default: Manifest pools read the book past their top levels only when it is nonzero.

Set the allowance to roughly **the transaction CU limit minus the compute needed by all other instructions**, with some extra headroom:

```text
prism_cu_budget = transaction_cu_limit - non_prism_cu_reserve - safety_margin
```

Reserve compute for instructions both before and after Prism, such as account creation, token transfers, and tip payments. Estimate their cost from simulation or representative transaction logs, allowing for variation. DEX swaps and other CPIs invoked by Prism are part of Prism's allowance; do not subtract them as separate instructions. Prism already keeps its own headroom inside the allowance, so the margin only needs to cover variation in the other instructions.

For example, with a transaction limit of **400,000 CU**, a **60,000 CU** reserve for other instructions, and **20,000 CU** of headroom, set `params.prism_cu_budget = Some(320_000)`. These are illustrative values; choose the reserve and margin for your transaction composition.

Set the transaction's compute-unit limit separately. This parameter tells Prism how much compute to plan around; it does not raise the transaction limit or guarantee execution will fit. If the subtraction leaves no positive allowance, increase the transaction budget or reduce the other work; `Some(0)` disables autosizing rather than imposing a zero-CU cap.

To disable autosizing, set `params.prism_cu_budget = None` (or `Some(0)`). Prism then runs a manual walk: `max_dynamic_walk_steps` is a fixed horizon of walk steps, shared by all legs of the route, with no compute check. `0` walks only the first liquid step. A manual walk does not adapt to the transaction's compute limit; choose the limit and the step count together.

### Three-hop pool menu (and longer)

A 3-hop candidate supplies both non-base mints and three markets that form `BASE ↔ A ↔ B ↔ BASE`:

```rust
let route_mints = vec![
    MintAccount {
        mint: USDC_MINT,
        token_program: SPL_TOKEN,
        user_ata: usdc_user_ata,
    },
    MintAccount {
        mint: TRUMP_MINT,
        token_program: SPL_TOKEN,
        user_ata: trump_user_ata,
    },
];

let pools = vec![
    // WSOL ↔ USDC
    MarketAccounts::RaydiumV4(RaydiumV4Accounts { /* ... */ }),
    // USDC ↔ TRUMP (the bridge market)
    MarketAccounts::MeteoraDlmm(MeteoraDlmmAccounts { /* ... */ }),
    // TRUMP ↔ WSOL
    MarketAccounts::MeteoraDlmm(MeteoraDlmmAccounts { /* ... */ }),
];
```

The pool entries remain unordered; their mint connectivity determines the executable route. A 4- or 5-hop menu adds the bridge markets between its non-base mints (`BASE ↔ A ↔ B ↔ C ↔ BASE`) and lists each of those mints in `route_mints`.

### Ordered routes (2–5 hops)

Supply every pool in execution order, then enable the flag:

```rust
// ordered_pools follows BASE -> A -> B -> C -> BASE for a 4-hop route.
// route_mints includes A, B, and C with their token programs and user ATAs.
let mut params = FindArbParams::new(signer, base, route_mints, ordered_pools);
params.ordered_route = true;
let ix = build_find_arb_instruction(params)?;
```

Prism uses every submitted pool in order, without route discovery or candidate selection. It validates that each leg starts at the mint the previous one ends at, from `base` back to `base`. The order is yours: a pool, an intermediate mint or `base` can come again (list each mint once in `route_mints`). On a sized route every leg is quoted on the state before the route, so a pool used twice gets an input that is not the best one, or no trade; use `fixed_amount` for those. Swap directions follow the connected mint path and must be supported by each adapter. `route_mints` order does not determine execution order.

The SDK checks the pool count (2–5, up to 6 with `fixed_amount`) and preserves pool account slices and market IDs in caller order. It does not fetch pool state or validate connectivity; those checks happen on-chain. Invalid routes fail. Valid routes still use input optimization and the usual profit checks, including `fail_if_no_profit` behavior.

Unordered menus reach the same hop counts; an ordered route skips discovery and candidate selection. Sizing is the same as for an unordered menu: a nonzero `prism_cu_budget` autosizes the walk, and `None` or `Some(0)` runs the manual walk with `max_dynamic_walk_steps` as the route's total step horizon. A route whose order earns no profit, or that contains a pool Prism cannot trade (see [Pools Prism Leaves Out](#pools-prism-leaves-out)), reads as no profit rather than an error. Account, transaction-size, and compute limits still apply; a supported hop count alone does not guarantee a transaction fits.

### Fixed-amount routes

When the caller has already chosen the route and the input, `fixed_amount` makes Prism a forwarder with the flashloan and the profit guard:

```rust
let mut params = FindArbParams::new(signer, base, route_mints, ordered_pools);
params.ordered_route = true;
params.fixed_amount = Some(amount_in_base_units);
params.min_profit_base_units = floor;
let ix = build_find_arb_instruction(params)?;
```

Prism checks the accounts and the route as for an ordered route, then swaps `fixed_amount` through the pools in order; each next leg swaps what the leg before it paid out. It runs no route discovery, no sizing and no quote, so `max_dynamic_walk_steps` and `prism_cu_budget` are unused. After the swaps, the transaction reverts with `Unprofitable` (5004) unless the realized profit is above `min_profit_base_units`. There is no outcome that succeeds without a trade. Prism's fee, the optional extra fee and the flashloan settle as usual.

Rules:

- `ordered_route` and `fail_if_no_profit` must both be true, and the amount nonzero.
- 2 to 6 pools: one more than a sized ordered route takes.
- Any market. Prism checks no market list on this path: the accounts are the caller's, and a wrong account fails inside the DEX or at the profit check. Prism's fixed-amount tests cover Raydium V4 (0), Raydium CP (1), Raydium CLMM (2, 10), Orca Whirlpool (3, 12), Meteora DAMM v2 (5), PancakeSwap (8, 11), Meteora DLMM (9), Manifest (17), Pump AMM v2 (30), Meteora DLMM Pro (31), BisonFi through DFlow (34), the Token Swap family (39 to 41) and Pump's bonding curve (42).
- The pool account slices are the same as for any route. The caller picks bin and tick arrays that cover the amount: Prism does not cut the input to the liquidity of the accounts sent, so a swap that needs more fails inside the DEX and the transaction reverts. For Meteora DLMM, send the first live bin array in the swap's direction from the active bin and the next ones the amount reaches (three slots). For DLMM Pro, send the current tick array and the next ones in the swap's direction.
- No rebate is claimed for the caller. On a Meteora DLMM leg, `host_fee_in` is forwarded as sent, so the caller's own token account on the pool's fee side receives the host share.

## Instruction Data

FindArb uses discriminator **13**. Integer fields are little-endian:

| Byte offset | Field |
| --- | --- |
| 0 | Discriminator: 13 |
| 1 | Flags (bit 3 enables ordered routes; no extra bytes. Bit 4 adds the fixed amount) |
| 2 | `max_dynamic_walk_steps` (manual walk horizon) |
| 3 | `num_mints` |
| 4 | `num_pools` |
| 5–12 | `min_profit_base_units` (u64) |
| 13–16 | `prism_cu_budget` (u32, always present) |
| 17–18, only with flag bit 2 | `extra_fee_bps` (u16) |
| next 8 bytes, only with flag bit 4 | `fixed_amount` (u64) |
| then | `num_pools` market ID bytes |

Rust exposes `prism_cu_budget: Option<u32>` and `extra_fee: Option<ExtraFee>`.
A budget of `None` or `Some(0)` encodes zero and disables autosizing;
`Some(nonzero_budget)` enables it for every route. Omitting `extra_fee`
removes its BPS field and account. Caller metadata may follow the declared
market ID list.

`prism_cu_budget` is for the Prism instruction alone, not the transaction CU limit:

```text
prism_cu_budget =
    requested_transaction_cu_limit
  - conservative_reserve_for_all_non_prism_instructions
  - caller_transaction_margin
```

The caller chooses the reserve and margin. The SDK serializes the allowance; it does not set the transaction compute limit. Autosizing is not a guarantee that execution fits the supplied allowance or transaction limit.

`min_profit_base_units` is denominated in the submitted base mint's atomic
units. For WSOL this is native lamports. For USDC, USDT, and USD1 it is
6-decimal token units; callers that use a native SOL lander tip must convert
that tip value into base units before building the instruction.

Flags:

```text
bit 0: flashloan
bit 1: fail_if_no_profit
bit 2: extra_fee present
bit 3: ordered_route (0x08), use all pools in submitted order
bit 4: fixed_amount (0x10), run the ordered route at the supplied input; needs bits 1 and 3
bits 5–7: reserved, must be zero
```

`num_mints` must be non-zero. The route mint list must not contain the base mint and must not contain duplicate mint pubkeys. Ordered routes require 2–5 pools, or up to 6 with `fixed_amount`. For unordered menus, the SDK does not check Prism's internal safety caps: at most 16 route mints, 16 pools, and 8 Meteora DLMM pools per instruction. Real transactions hit the 64-account limit first.

## Settlement Accounts

Prism has one vault authority:

```text
VAULT_AUTH = PDA([b"vault_auth", WSOL_MINT], PRISM_PROGRAM_ID)
           = 6jM8tJbomfcjgP343TsT13duo7bxvEVq5jftjPytDq6M
```

Prism supports four SPL Token base mints for settlement: WSOL, USDC, USDT, and USD1. Any other base mint is rejected before route execution.

Flashloan mode is available only for WSOL and USDC base mints. The vault account is the SPL-token ATA owned by `VAULT_AUTH` for the selected base mint:

```text
WSOL vault = ATA(VAULT_AUTH, WSOL_MINT, SPL_TOKEN)
           = AsnFKUNo4oXzHuu91WTgB2mUT1bcsx9kKyurhAyeur56

USDC vault = ATA(VAULT_AUTH, USDC_MINT, SPL_TOKEN)
           = ApvRzpyA7EXKqGaZ78JPXyjyFUFTqRaSDenPj95dPows
```

When `flashloan = true`, the SDK emits the selected vault ATA plus `VAULT_AUTH` in the account prefix. Prism borrows the current vault balance into the signer's base ATA, executes the selected route, then transfers principal plus protocol fee from the signer's base ATA back into the same vault. That means successful flashloan fees accrue directly in the WSOL or USDC flashloan vault.

When `flashloan = false`, there is no vault authority account in the prefix. `FEE_OWNER` is the same pubkey as `VAULT_AUTH`, and the SDK emits only the writable fee recipient ATA:

```text
WSOL fee ATA = ATA(FEE_OWNER, WSOL_MINT, SPL_TOKEN)
             = AsnFKUNo4oXzHuu91WTgB2mUT1bcsx9kKyurhAyeur56

USDC fee ATA = ATA(FEE_OWNER, USDC_MINT, SPL_TOKEN)
             = ApvRzpyA7EXKqGaZ78JPXyjyFUFTqRaSDenPj95dPows

USDT fee ATA = ATA(FEE_OWNER, USDT_MINT, SPL_TOKEN)
             = 9a76tENsmkTumYbA46r6FD9raFb74RKNcJ4ey4R61gwt

USD1 fee ATA = ATA(FEE_OWNER, USD1_MINT, SPL_TOKEN)
             = Egv1XeHAL4LxU59jDgQm3Q7jeqAm5SSyq8xGjEdHDZzh
```

This non-flashloan path supports WSOL, USDC, USDT, and USD1. The transfer is fee-only; no principal is repaid because Prism did not borrow from a vault.

Prism charges a 10% protocol fee only on realized profit from profitable arbitrage. The fee is paid through the selected flashloan vault or non-flashloan fee-recipient ATA. Failed attempts and attempts where Prism finds no profitable route do not pay this protocol fee.

The SDK computes these addresses internally. It also exposes `prism_flashloan_vault_accounts(base_mint)`, `prism_fee_recipient_ata(base_mint, base_token_program)`, `prism_base_mint_supported(base_mint)`, and `associated_token_address(owner, mint, token_program)` for callers that want to inspect or pre-create the same accounts.

### Optional third-party fee

Set `extra_fee: Some(ExtraFee { token_account, bps })` to add a fee independently
of Prism's protocol fee. The recipient must be an existing, initialized,
unfrozen SPL Token account for the base mint; supply its token-account address,
not its owner's wallet address. The SDK marks it writable. It must differ from
the signer's base token account and Prism's settlement destination.

Rates must be `1..=8999`, keeping the combined rate below 10,000 BPS with Prism's
configured 1,000 BPS fee. Both fees independently round down on the same realized
profit basis, including actual base-mint cashback and the applicable
minimum-profit deduction. The extra fee does not reduce Prism's fee; an exemption
from Prism's fee does not waive the extra fee. A fee that rounds to zero needs
no transfer. Both fees and any borrowed principal must be paid in full or
execution reverts.

## Account Prefix

Base prefix:

```text
0 signer                 writable signer
1 base user ATA          writable
2 base mint              readonly
3 base token program     readonly
```

Flashloan prefix appends:

```text
4 Prism base vault ATA   writable
5 Prism base vault auth  readonly
```

Non-flashloan prefix appends:

```text
4 Prism fee ATA          writable
```

The flashloan prefix supports WSOL and USDC. The non-flashloan prefix supports WSOL, USDC, USDT, and USD1.

When `extra_fee` is present, its writable token account comes next: index **6** with flashloan or index **5** without flashloan.

Each route mint then appends:

```text
token program            readonly
user ATA                 writable
```

## Market IDs

```text
0  RaydiumV4
1  RaydiumCp
2  RaydiumClmm
3  OrcaWhirlpool
5  MeteoraDammV2
6  MeteoraPools
7  PumpfunAmm
8  Pancakeswap
9  MeteoraDlmm
10 RaydiumClmmT22
11 PancakeswapT22
12 OrcaWhirlpoolT22
13 ByrealClmm
14 ByrealClmmT22
15 HumidifiSwapV2
16 HumidifiSwap
17 Manifest
18 AlphaQ
19 AlphaQT22
20 GoonfiV2
21 SolfiV2
22 FutarchySpot
23 Fusion
24 BisonFi
25 Tessera
26 ZeroFi
28 GoonfiV2T22
29 ByrealDynamic
30 PumpfunAmmV2
31 MeteoraDlmmPro
32 Hylo
33 Archer
34 BisonFiDflow
35 OneDex
36 Scorch
37 Denali
38 Deriverse
39 SplTokenSwap
40 OrcaTokenSwapV1
41 OrcaTokenSwapV2
42 PumpfunCurve
```

These are wire IDs emitted by this SDK. IDs 4 and 27 are not supported: `MarketId::try_from` returns `UnsupportedMarketId` for both. Legacy DLMM wire ID 4 is intentionally not exposed: `MeteoraDlmm` always emits wire ID 9 and the 16-account `swap2` layout, including for SPL/SPL pools. The deprecated `MarketAccounts::MeteoraDlmmT22` and `MarketId::MeteoraDlmmT22` names remain source aliases for the same wire ID 9 and layout; they do not emit ID 4.

## Market Accounts

Callers pass `FindArbParams` with `pools: Vec<MarketAccounts>`, where `MarketAccounts` lives under `prism_client_sdk::markets`. Each variant wraps a market-specific struct from its family module, such as `markets::raydium::RaydiumV4Accounts` or `markets::meteora::MeteoraDlmmAccounts`, with only the dynamic pubkeys the caller must know. The SDK derives the wire market ID, inserts Prism's fixed program IDs, authorities, sysvars, event authorities, and token-program constants, then emits the full remaining-account list in Prism's order with the correct writable/readonly flags.

There is no separate market id field to keep in sync with a raw pubkey slice. If the variant is `MarketAccounts::RaydiumV4`, the instruction data receives market id `0` and the Raydium v4 account layout is emitted.

The following paired families use one caller-facing variant for SPL Token and Token-2022 pools:

```text
MarketAccounts::RaydiumClmm
MarketAccounts::OrcaWhirlpool
MarketAccounts::MeteoraDlmm
MarketAccounts::Pancakeswap
MarketAccounts::ByrealClmm
MarketAccounts::AlphaQ
MarketAccounts::GoonfiV2
```

Supply both endpoint mint addresses and their exact token program IDs in the account struct. DLMM validates both IDs but always emits its `swap2` wire ID and slice. For the other paired families, both SPL Token programs select the normal wire ID and either Token-2022 program selects the `T22` wire ID and slice. AlphaQ is narrower: it supports SPL/SPL and Token-2022-left/SPL-right only. Unsupported program IDs and unsupported AlphaQ orientations return `BuildError`.

This selection is deterministic and performs no RPC calls. The caller remains responsible for reading the mint owners or otherwise supplying the correct token program IDs. `MarketAccounts::try_market_id()` and `try_account_count()` expose the same checked resolution used by the arb builders; invalid token programs never produce a public wire ID or count.

The remaining explicit `MarketAccounts::*T22` variants are temporarily available as deprecated compatibility aliases. The deprecated `MeteoraDlmmT22` alias accepts either SPL or Token-2022 programs and resolves to the canonical ID 9 Swap2 layout. Other checked aliases reject an all-SPL selection, and `AlphaQT22` specifically requires Token-2022-left/SPL-right. The legacy `RaydiumClmmT22Accounts`, `PancakeswapT22Accounts`, and `ByrealClmmT22Accounts` structs do not carry token-program fields, so those three aliases retain forced-T22 behavior that the SDK cannot validate from their inputs.

Documented optional placeholders are represented as `Option<Pubkey>`:

```text
MeteoraDlmmAccounts.host_fee_in
  None emits the DLMM program id placeholder.

MeteoraDammV2Accounts.instructions_sysvar_or_program_sentinel
  Some(Sysvar1nstructions1111111111111111111111111) for rate-limiter pools.
  None emits the DAMM v2 program id sentinel. Any other key fails on chain.

PumpfunAmmAccounts.user_volume_accumulator_wsol_ata
  Some(account) for cashback pools.
  None emits the Pumpfun AMM program id placeholder. Prism trades market 7
  only on cashback pools; submit other Pump pools as market 30.

PumpfunAmmAccounts.pool_v2
  Some(account) for creator-feature pools.
  None emits the Pumpfun AMM program id placeholder.

MeteoraDlmmProAccounts.tick_array_bitmap_extension
  Some(PDA ["bitmap", pool]) when the pool has an initialized bitmap extension.
  None emits the DLMM Pro program id placeholder, read-only.

MeteoraDlmmProAccounts.tick_arrays
  Three slots. Some(tick array of the pool) or None for an empty slot.
  None emits the DLMM Pro program id placeholder, read-only.

ArcherAccounts.maker_books
  Four slots. Some(maker book of the market) or None for an empty slot.
  None emits the Archer program id placeholder, read-only.
```

CLMM current tick-array placeholder:

`RaydiumClmm`, `Pancakeswap`, and `ByrealClmm` also accept the family's DEX program id in `tick_array_cur`. The SDK emits that placeholder read-only (`W*` in the slices below): Prism leaves it out of the swap, and a writable program id would write-lock the DEX program. Use this only after checking that the mathematical current tick-array PDA does not exist, or when another supplied tick-array slot intentionally carries the first valid tick array for the swap direction. `tick_array_prev` and `tick_array_next` must not be program-id placeholders; any slot Prism may use as the first CPI tick array must be a loadable tick-array account.

All other fields are required. The SDK does not invent dynamic pool accounts, derive user ATAs, discover token programs, choose tick arrays, check tick-array existence, or fetch state. It only selects a wire layout from the token programs the caller supplied. Meteora DLMM Pro, Archer and Hylo are the exceptions: `MeteoraDlmmProPool` derives the pool's accounts and chooses its tick arrays from the pool account data the caller passes in, `select_maker_books` chooses an Archer slot's books from the book accounts the caller passes in, and `HyloAccounts` derives a Hylo slot from the collateral mint.

## Emitted Pool Slices

The SDK emits each pool as one contiguous account slice. The slice order must match the `MarketAccounts` variant order in `FindArbParams.pools`, because Prism slices the remaining accounts by the emitted `market_ids`.

Legend:

```text
W   writable
    read-only
SDK constant  inserted by the SDK
caller        supplied through the typed account struct
```

### Raydium V4

```text
0  W   pool_state                         caller
1      Raydium v4 authority               SDK constant
2  W   coin_vault                         caller
3  W   pc_vault                           caller
4      Raydium v4 program                 SDK constant
```

### Raydium CP

```text
0  W   pool_state                         caller
1      amm_config                         caller
2      Raydium CP vault authority         SDK constant
3  W   token_0_vault                      caller
4  W   token_1_vault                      caller
5      token_0_mint                       caller
6      token_1_mint                       caller
7  W   observation_state                  caller
8      Raydium CP program                 SDK constant
```

### CLMM Base

Used by `RaydiumClmm`, `Pancakeswap`, and `ByrealClmm`.

```text
0      amm_config                         caller
1  W   pool_state                         caller
2  W   token_vault_0                      caller
3  W   token_vault_1                      caller
4  W   observation_state                  caller
5      SPL Token program                  SDK constant
6      DEX program                        SDK constant for variant
7  W   tick_array_bitmap_ext              caller
8  W   tick_array_prev                    caller
9  W*  tick_array_cur                     caller, or DEX program id placeholder
10 W   tick_array_next                    caller
```

### CLMM Token-2022

Automatically selected for `RaydiumClmm`, `Pancakeswap`, and `ByrealClmm` when either supplied endpoint token program is Token-2022.

```text
0      amm_config                         caller
1  W   pool_state                         caller
2  W   token_vault_0                      caller
3  W   token_vault_1                      caller
4  W   observation_state                  caller
5      SPL Token program                  SDK constant
6      Token-2022 program                 SDK constant
7      Memo v3 program                    SDK constant
8      token_mint_0                       caller
9      token_mint_1                       caller
10     DEX program                        SDK constant for variant
11 W   tick_array_bitmap_ext              caller
12 W   tick_array_prev                    caller
13 W*  tick_array_cur                     caller, or DEX program id placeholder
14 W   tick_array_next                    caller
```

### Orca Whirlpool

```text
0      SPL Token program                  SDK constant
1  W   whirlpool                          caller
2  W   vault_a                            caller
3  W   vault_b                            caller
4  W   tick_array_prev                    caller
5  W   tick_array_cur                     caller
6  W   tick_array_next                    caller
7  W   oracle                             caller
8      Orca Whirlpool program             SDK constant
```

### Orca Whirlpool Token-2022

Automatically selected for `OrcaWhirlpool` when either supplied endpoint token program is Token-2022.

```text
0      token_program_a                    caller
1      token_program_b                    caller
2      Memo v3 program                    SDK constant
3  W   whirlpool                          caller
4      token_mint_a                       caller
5      token_mint_b                       caller
6  W   vault_a                            caller
7  W   vault_b                            caller
8  W   tick_array_prev                    caller
9  W   tick_array_cur                     caller
10 W   tick_array_next                    caller
11 W   oracle                             caller
12     Orca Whirlpool program             SDK constant
```

### Meteora DLMM (wire MarketId 9, Swap2)

`MeteoraDlmm` always emits this layout for both SPL Token and Token-2022 pools. The SDK does not expose or emit legacy wire ID 4. Its deprecated `MeteoraDlmmT22` source alias emits this same layout and wire ID 9.

```text
0  W   lb_pair                            caller
1  W*  bin_array_bitmap_ext               caller
2  W   reserve_x                          caller
3  W   reserve_y                          caller
4      token_x_mint                       caller
5      token_y_mint                       caller
6  W   oracle                             caller
7  W*  host_fee_in or DLMM placeholder    caller option or SDK constant
8      token_x_program                    caller
9      token_y_program                    caller
10     Memo v3 program                    SDK constant
11     DLMM event authority               SDK constant
12     DLMM program                       SDK constant
13 W   bin_array_prev                     caller
14 W   bin_array_cur                      caller
15 W   bin_array_next                     caller
```

`W*`: a real account is writable. The DLMM program id placeholder is emitted
read-only, so the transaction does not write-lock the DLMM program id (that lock
conflicts with every other DLMM swap).

The `prev/cur/next` field names are retained API names for the three fixed
slots. Bitmap-aware callers may supply a compact directional live-array union
there, including duplicated or gap-shifted arrays; Prism validates and orders
the accounts for Swap2 on-chain.

### Meteora DAMM v2

```text
0      pool authority                     SDK constant
1  W   pool                               caller
2  W   token_a_vault                      caller
3  W   token_b_vault                      caller
4      token_a_mint                       caller
5      token_b_mint                       caller
6      token_a_program                    caller
7      token_b_program                    caller
8      DAMM v2 event authority            SDK constant
9      DAMM v2 program                    SDK constant
10     instructions sysvar or sentinel    caller option or SDK constant
```

### Meteora Pools

```text
0  W   pool                               caller
1  W   a_vault                            caller
2  W   b_vault                            caller
3  W   a_token_vault                      caller
4  W   b_token_vault                      caller
5  W   a_vault_lp_mint                    caller
6  W   b_vault_lp_mint                    caller
7  W   a_vault_lp                         caller
8  W   b_vault_lp                         caller
9  W   protocol_fee_a                     caller
10 W   protocol_fee_b                     caller
11     vault_program                      caller
12     SPL Token program                  SDK constant
13     Meteora Pools program              SDK constant
```

### Meteora DLMM Pro (market 31)

Use `MarketAccounts::MeteoraDlmmPro(markets::meteora_dlmm_pro::MeteoraDlmmProAccounts { ... })` for market **31** and its **14-account** layout. Despite its name, DLMM Pro is a concentrated-liquidity pool (sqrt price, ticks, sparse tick arrays of 128 tick slots, a 1,024-bit tick-array bitmap inside the pool account) with limit orders on ticks. It is not a bin pool: nothing of the Meteora DLMM bin-array layout applies. Prism trades market 31 since its mainnet deploy at slot 474,706,925; an older Prism build rejects the ID with `Custom(1004)`.

```text
0  W   pool                               caller
1  W   reserve_x                          caller; pool data offset 72
2  W   reserve_y                          caller; pool data offset 104
3      token_x_mint                       caller; pool data offset 8
4      token_y_mint                       caller; pool data offset 40
5  W   oracle                             caller; PDA ["oracle", pool]
6  W*  tick_array_bitmap_extension        caller; PDA ["bitmap", pool], or the DLMM Pro program id read-only
7      pool authority                     SDK constant
8      event authority                    SDK constant
9      SPL Memo program                   SDK constant
10     DLMM Pro program                   SDK constant
11 W*  tick_array_0                       caller; a tick array of the pool, or the DLMM Pro program id read-only
12 W*  tick_array_1                       caller; same
13 W*  tick_array_2                       caller; same
```

The slice carries no token program and no user account. Prism takes them from the instruction prefix, so the `MintAccount` of each pool mint in `base` or `route_mints` must name the mint's owner program (SPL Token or Token-2022). The wire ID is 31 for every combination.

#### Building the slice from the pool account

The whole slice follows from the pool account, so the SDK decodes it. Fetch the pool account (owner `dPro1D5wiqnGMH8vMDG23jh35btTHoWdyqXjqkqxe8n`, 648 bytes, or 1,000 with liquidity mining), then:

```rust
use prism_client_sdk::markets::{meteora_dlmm_pro::MeteoraDlmmProPool, MarketAccounts};

let pool_state = MeteoraDlmmProPool::decode(&pool_account_data)?;
let accounts = pool_state.accounts(pool_address)?;
let slot = MarketAccounts::MeteoraDlmmPro(accounts);
```

`decode` reads the mints, reserves, `tick_current`, `tick_spacing`, range liquidity, sqrt price, status, fee modes, extension bits, the bitmap-extension flag and the tick-array bitmap. It returns `BuildError::InvalidPoolData` for data that is too short or carries another discriminator. It does not check the account owner.

`accounts` derives the oracle, the bitmap extension when `bitmap_extension_initialized` is set, and the tick arrays. It needs no other account: the tick arrays are addresses derived from the bitmap, so the caller does not have to fetch them. The PDA helpers are public too: `oracle_address`, `tick_array_bitmap_extension_address`, `tick_array_address` (`["tick_array", pool, index as i32 LE]`) and `reserve_address` (`["reserve", mint, pool]`).

#### Tick arrays

The array holding the current tick has index `floor(floor(tick_current / tick_spacing) / 128)`. The pool bitmap (pool data offset 408, bit `index + 512`, indexes -512 to 511) marks the arrays that hold liquidity or orders.

Prism reads only marked arrays. It trades a direction only when the first marked array that way, counted from the current array inclusive, is among the three slots; otherwise that direction is dead. Its walk then continues through the next marked arrays and ends at the first one that was not submitted, so the submitted arrays cap the size of the leg.

`MeteoraDlmmProPool::tick_array_indexes` picks the three slots accordingly:

1. the first marked array of each direction. When the current array is marked it is the first array of both, and takes one slot;
2. then the next marked arrays outward, one per side, lower side first. A side with no marked array left gives its slot to the other side.

Both directions are live whenever the pool has liquidity on both sides. An unmarked current array is never submitted: Prism leaves it out of the swap, and the account may not exist. Slots with no array take the program id. The order is the current array if selected, then the lower arrays from the nearest, then the upper arrays from the nearest; Prism accepts any order.

`first_tick_array_index(swap_for_y)` returns a direction's first marked array (`swap_for_y = true` sells token X, toward lower indexes), or `None` when the pool has no liquidity that way. A pool with liquidity on one side only builds a slot that trades one way. A pool with an empty bitmap is refused.

The choice is a snapshot of the pool account. When the price moves out of the submitted arrays, decode the pool again and rebuild.

#### Pools the SDK refuses

`accounts` returns `BuildError::UnsupportedPoolState` for a pool Prism leaves out or cannot trade, as far as the pool account shows it. `skip_reason` returns the same answer as a `MeteoraDlmmProSkip` value:

| `MeteoraDlmmProSkip` | Pool state |
| --- | --- |
| `SwapsDisabled` | `pool_status` bit 0 is set. |
| `UnsupportedExtension` | An extension bit other than liquidity mining, such as activation access. |
| `BitmapExtensionBelowSpacing7` | An initialized bitmap extension at a tick spacing under 7, where tick arrays can sit past the pool bitmap. At a spacing of 7 or more the pool trades and the extension account is passed. |
| `LiquidityTooLarge` | Range liquidity of 2^64 or more. |
| `ZeroTickSpacing`, `UnknownCollectFeeMode`, `UnknownBaseFeeMode` | Malformed or unknown configuration. |
| `NoLiquidity` | The pool bitmap marks no tick array. Prism does not skip such a pool, but it cannot trade it in either direction, so the slot would be wasted. Most DLMM Pro pools on mainnet are in this state. |

All five base fee modes (fixed, the two time schedulers, the two market-cap schedulers) and both collect fee modes are supported.

Not visible in the pool account, so not checked by the SDK: Prism also leaves out a pool whose Token-2022 mint has an active transfer fee, a transfer hook, `NonTransferable`, or a paused state. Read the mint accounts for those.

### Hylo (market 32)

Use `MarketAccounts::Hylo(markets::hylo::HyloAccounts { ... })` for market **32** and its **13-account** layout: a levercoin pair of the Hylo exchange. Side A is the collateral, side B its levercoin; A to B mints the levercoin and B to A redeems it, both at an oracle price. Prism trades the five pairs of `hylo::TRADED_PAIRS`: the LST pair jitoSOL (levercoin xSOL, the SOL/USD feed; Hylo refuses the other LSTs) and the exo pairs cbBTC, ZEC, ONyc and HYPE (each its own levercoin and feed). Every mint of these pairs is an SPL Token mint. An older Prism build rejects the ID with `Custom(1004)`.

```text
0  W*  hylo                               SDK constant; PDA ["hylo"]; writable for an LST pair, read-only for an exo pair
1  W*  pair state                         derived; PDA ["lst_header", mint] or ["exo_pair", mint]; writable for an exo pair, read-only for an LST pair
2  W   collateral vault                   derived; ATA of the vault authority for the collateral mint
3  W   fee vault                          derived; ATA of the fee authority for the collateral mint
4      collateral mint                    caller
5  W   levercoin mint                     derived; xSOL (LST), PDA ["exo_levercoin", collateral] (exo)
6      Pyth price feed                    derived; SOL/USD (LST), the exo pair's own (offset 0x2c)
7      vault authority                    derived; PDA ["vault_auth", mint] (LST) or ["exo_vault_auth", mint] (exo)
8      fee authority                      derived; PDA ["fee_auth", mint]
9      levercoin mint authority           derived; PDA ["mint_auth", levercoin mint]
10     SPL Token                          SDK constant
11     event authority                    SDK constant; PDA ["__event_authority"]
12     Hylo exchange program              SDK constant
```

`derived` fields are struct fields that `HyloAccounts::lst` and `HyloAccounts::exo` fill in. An LST mint or redeem writes the `hylo` account, an exo one writes the pair state: the SDK passes that one writable and the other read-only. A read-only exo pair state fails the transaction.

```rust
use prism_client_sdk::markets::{hylo::{HyloAccounts, HyloExoPair, JITOSOL_MINT}, MarketAccounts};

let jitosol = MarketAccounts::Hylo(HyloAccounts::lst(JITOSOL_MINT)?);
// An exo pair's feed is in the pair account (owner HYEXCHtHkBagdStcJCp3xbbb9B7sdMdWXFNj6mdsG4hn).
let hype = MarketAccounts::Hylo(HyloExoPair::decode(&exo_pair_account_data)?.accounts()?);
```

`HyloAccounts::traded(mint, exo_feed)` returns `None` for a collateral Prism does not trade. No pair touches a Prism base mint: put both the collateral and the levercoin in `route_mints` and use the pair as a middle leg.

### Archer (market 33)

Use `MarketAccounts::Archer(markets::archer::ArcherAccounts { ... })` for market **33** and its **10-account** layout. Archer is an exchange of maker books: the market account holds the mints, vaults, lot sizes and fees but no liquidity; each maker owns a `MakerBook` of up to 16 bid and 16 ask levels, and a swap matches the books the slot names, by price, pro rata at one price. Side A is the base mint, side B the quote mint. The live markets are quoted in USDC, on SPL and Token-2022 (tokenized-stock) bases. An older Prism build rejects the ID with `Custom(1004)`.

```text
0  W   market                             caller; the MarketStateHeader (272 bytes)
1  W   base_vault                         caller; market data offset 104
2  W   quote_vault                        caller; market data offset 136
3      base_mint                          caller; market data offset 40
4      quote_mint                         caller; market data offset 72
5      Archer program                     SDK constant
6  W*  maker_book_0                       caller; a MakerBook of the market, or the Archer program id read-only
7  W*  maker_book_1                       caller; same
8  W*  maker_book_2                       caller; same
9  W*  maker_book_3                       caller; same
```

The slice carries no token program and no user account. Prism takes them from the instruction prefix, so the `MintAccount` of each mint must name the mint's owner program. The wire ID is 33 for every combination.

#### Choosing the books

The market's `MakerRegistry` (PDA `["maker_registry", market]`, `maker_registry_address`) lists its seated books. A book is the PDA `["maker", market, maker]` (`maker_book_address`). Fetch the market, the registry, then the registry's books (all owned by `Archer8kgiavM61GyusMzaaS2ft5sALtNsD1HxkUPMhy`), and:

```rust
use prism_client_sdk::markets::{archer::*, MarketAccounts};

let market = ArcherMarket::decode(&market_data)?;
let registry = ArcherMakerRegistry::decode(&registry_data)?;
// (address, data) of each registry book the caller fetched and found owned by Archer
let books: Vec<(Pubkey, ArcherMakerBook)> = fetched_books
    .iter()
    .filter_map(|(address, data)| ArcherMakerBook::decode(data).ok().map(|book| (*address, book)))
    .collect();
let chosen = select_maker_books(&market_address, &books, current_slot);
let slot = MarketAccounts::Archer(market.accounts(market_address, chosen)?);
```

`select_maker_books` keeps a book of this market that is active, has an active level, and is not expired for longer than `EXPIRY_GRACE_SLOTS` (150 slots, 30 s; a market-maker book expires within seconds and is requoted continuously). The touch is the best bid and ask over those books; a book is kept when its best bid or best ask is within `NEAR_TOUCH_BPS` (1%) of the touch on that side. The four slots go to the kept books by side, alternating bid and ask, nearest first, market-maker books first at one price. On the live markets this is the market-maker book (or two), plus the limit-order books that quote near it.

Prism fails the whole instruction, not just the pool, when a book slot names an account that is not a 776-byte `MakerBook` of this market owned by Archer: a book of another market, a book of the older 712-byte layout (it does not decode), or a closed account. `select_maker_books` never returns the first two; refresh the choice regularly for the third. Prism also refuses the pool for a book with a fractional tick conversion or unsorted levels, which `select_maker_books` leaves out (`ArcherMakerBook::refused`). A book the swap skips (suspended, expired, quoted before the cluster's last restart, unable to fund its deferred quote rebalance) costs only its account.

#### Markets the SDK refuses

`accounts` returns `BuildError::UnsupportedPoolState` for a market Prism leaves out, as far as the market account shows it, or for a slot with no book. `skip_reason` returns the same answer as an `ArcherSkip` value:

| `ArcherSkip` | Market state |
| --- | --- |
| `NotActive` | Paused, closed or frozen. |
| `UnsupportedFees` | A positive maker fee, or a maker rebate over the taker fee. A rebate the taker fee covers trades. |
| `UnsupportedParams` | A zero lot size, tick or unit, or a base lot at one tick that is not a whole number of quote lots. |
| `NoBook` | `accounts` was given no book. |

Not visible in the market account, so not checked by the SDK: Prism also leaves out a market whose Token-2022 mint has an active transfer fee, a transfer hook, `NonTransferable`, or a paused state, and reads no trade on a Token-2022 quote mint.

### Pumpfun AMM

```text
0  W   pool                               caller
1      global config                      SDK constant
2      base_mint                          caller
3      quote_mint                         caller
4  W   pool_base_vault                    caller
5  W   pool_quote_vault                   caller
6      fee_recipient                      caller
7  W   fee_recipient_ata                  caller
8      base_token_program                 caller
9      quote_token_program                caller
10     system program                     SDK constant
11     associated token program           SDK constant
12     event authority                    SDK constant
13     Pumpfun AMM program                SDK constant
14 W   creator_vault_ata                  caller
15     creator_vault_authority            caller
16     global accumulator                 SDK constant
17 W   user_volume_accumulator            caller
18     fee_config                         SDK constant
19     fee_program                        SDK constant
20 W   user_volume_accumulator_wsol_ata   caller option when present
20     Pumpfun AMM placeholder            SDK constant when option is None
21     pool_v2 or Pumpfun placeholder     caller option or SDK constant
22     swap_fee_recipient                 caller
23 W   swap_fee_ata                       caller
```

### Pumpfun AMM v2

Use `MarketAccounts::PumpfunAmmV2(markets::pumpfun::PumpfunAmmV2Accounts { ... })` for market **30** and its **17-account** layout. Both token-program fields accept SPL Token or Token-2022; the wire ID remains 30 for every combination. The existing `PumpfunAmm` variant retains market 7 and its 24-account layout.

```text
0  W   pool                               caller
1  W   user                               caller; same as FindArbParams.signer
2      global config                      SDK constant
3      base_mint                          caller
4      quote_mint                         caller
5  W   user_base_token_account            caller
6  W   user_quote_token_account           caller
7  W   pool_base_vault                    caller
8  W   pool_quote_vault                   caller
9      base_token_program                 caller
10     quote_token_program                caller
11     system program                     SDK constant
12 W   user_volume_accumulator            caller
13     fee_config                         SDK constant
14 W   buyback_fee_recipient              caller; quote-token ATA, not wallet
15     event authority                    SDK constant
16     Pumpfun AMM program                SDK constant
```

`user` must equal `FindArbParams.signer`. User token accounts and token programs must match the corresponding `MintAccount` entries in `base` or `route_mints`, in pool base/quote order for either swap direction.

Cashback pools must use market 7. The buyback recipient's quote-token ATA must already exist, even when its fee is zero. Both directions require the user's volume accumulator PDA; first use may create it and top up rent for an older pool account. The caller supplies these addresses.

### HumidiFi Swap v2

```text
0  W   pool                               caller
1  W   base_vault                         caller
2  W   quote_vault                        caller
3      clock sysvar                       SDK constant
4      instructions sysvar                SDK constant
5      base_mint                          caller
6      quote_mint                         caller
7  W   side_table                         caller
8      jito_vote                          caller
9      HumidiFi program                   SDK constant
```

### HumidiFi Swap

```text
0  W   pool                               caller
1  W   base_vault                         caller
2  W   quote_vault                        caller
3      clock sysvar                       SDK constant
4      instructions sysvar                SDK constant
5      jito_vote                          caller
6      HumidiFi program                   SDK constant
```

### Manifest

```text
0  W   market                             caller
1  W   base_vault                         caller
2  W   quote_vault                        caller
3      base_mint                          caller
4      quote_mint                         caller
5      system program                     SDK constant
6      Manifest program                   SDK constant
```

### AlphaQ

```text
0  W   pool                               caller
1  W   market_stats                       caller
2  W   vault_left                         caller
3  W   vault_right                        caller
4      instructions sysvar                SDK constant
5      SPL Token program                  SDK constant
6      mint_left                          caller
7      mint_right                         caller
8      AlphaQ program                     SDK constant
```

### AlphaQ Token-2022

Automatically selected for `AlphaQ` when `token_program_left` is Token-2022 and `token_program_right` is SPL Token.

```text
0  W   pool                               caller
1  W   market_stats                       caller
2  W   vault_left                         caller
3  W   vault_right                        caller
4      instructions sysvar                SDK constant
5      SPL Token program                  SDK constant
6      mint_left                          caller
7      mint_right                         caller
8      AlphaQ program                     SDK constant
9      Token-2022 program                 SDK constant
```

### GoonFi v2

```text
0  W   pair                               caller
1  W   vault_a                            caller
2  W   vault_b                            caller
3      mint_a                             caller
4      mint_b                             caller
5      side_price                         caller
6  W   global_state                       caller
7      instructions sysvar                SDK constant
8      SPL Token program                  SDK constant
9      GoonFi v2 program                  SDK constant
```

### GoonFi v2 Token-2022

Automatically selected for `GoonfiV2` when either supplied endpoint token program is Token-2022.

```text
0  W   pair                               caller
1  W   vault_a                            caller
2  W   vault_b                            caller
3      mint_a                             caller
4      mint_b                             caller
5      side_price                         caller
6  W   global_state                       caller
7      instructions sysvar                SDK constant
8      SPL Token program                  SDK constant
9      Token-2022 program                 SDK constant
10     GoonFi v2 program                  SDK constant
```

### ZeroFi

```text
0  W   pool                               caller
1      oracle                             caller
2  W   side_a                             caller
3  W   vault_a                            caller
4  W   side_b                             caller
5  W   vault_b                            caller
6      mint_a                             caller
7      mint_b                             caller
8      instructions sysvar                SDK constant
9      ZeroFi program                     SDK constant
```

### SolFi v2

```text
0  W   pair                               caller
1      oracle                             caller
2      global_config                      caller
3  W   base_vault                         caller
4  W   quote_vault                        caller
5      instructions sysvar                SDK constant
6      base_mint                          caller
7      quote_mint                         caller
8      base_token_program                 caller
9      quote_token_program                caller
10     SolFi v2 program                   SDK constant
```

### Futarchy Spot

```text
0  W   dao                                caller
1  W   amm_base_vault                     caller
2  W   amm_quote_vault                    caller
3      event authority                    SDK constant
4      Futarchy program                   SDK constant
```

### Fusion

```text
0      token_program_a                    caller
1      token_program_b                    caller
2      Memo v3 program                    SDK constant
3  W   pool                               caller
4      token_mint_a                       caller
5      token_mint_b                       caller
6  W   token_vault_a                      caller
7  W   token_vault_b                      caller
8  W   tick_array_cur                     caller
9  W   tick_array_above_1                 caller
10 W   tick_array_above_2                 caller
11 W   tick_array_below_1                 caller
12 W   tick_array_below_2                 caller
13     Fusion program                     SDK constant
```

### BisonFi

```text
0  W   pool                               caller
1  W   vault_a                            caller
2  W   vault_b                            caller
3      instructions sysvar                SDK constant
4      trailing account                   SDK constant
5      BisonFi program                    SDK constant
6      Prism program                      SDK constant
```

To comply with BisonFi's account enforcement, the SDK automatically includes
the Jito vote account `J1to1yufRnoWn81KYg1XkTWzmKjnYSnmE2VY8DGUJ9Qv`.
Because Jito bundles reject transactions containing vote accounts, routes that
include this slice cannot be submitted through Jito bundles. Use
[market 34](#bisonfi-through-dflow-market-34) for the same pools in a bundle.

Prism scouts and executes both directions (mint A -> mint B and mint B -> mint A),
as a direct or a bridge pool. The slice keeps vault A then vault B for either
direction. A BisonFi pool with a Token-2022 mint is left out.

### BisonFi through DFlow (market 34)

```text
0   W   pool                               caller
1   W   vault_a                            caller
2   W   vault_b                            caller
3       tick feed                          SDK constant (BISONFI_TICK_FEED)
4       BisonFi program                    SDK constant
5       DFlow program                      SDK constant (DFLOW)
6       DFlow event authority              SDK constant (DFLOW_EVENT_AUTHORITY)
7       instructions sysvar                SDK constant
8       associated token program           SDK constant
9       Token-2022 program                 SDK constant
10      system program                     SDK constant
```

`MarketAccounts::BisonFiDflow(BisonFiDflowAccounts { pool, vault_a, vault_b })`
takes the same three keys as `BisonFi`. Prism swaps through the DFlow
aggregator ([`DF1ow4tspfHX9JwWJsAb9epbkA8hmpSEAtxXy1V27QBH`](https://solscan.io/account/DF1ow4tspfHX9JwWJsAb9epbkA8hmpSEAtxXy1V27QBH)),
which calls BisonFi with its own event authority as BisonFi's caller signer.
The slice names no vote account, so a route with this leg can go in a Jito
bundle.

What differs from market 24:

- the price is BisonFi's for DFlow's caller: each pool's DFlow table caps the
  inventory near the center and widens the far rungs, so a large swap fills
  lower than on market 24; small swaps match. Prism quotes this exactly;
- pools whose market tick mode refuses a direct caller (SOL/USDT today) trade
  here and not on market 24;
- the leg costs about 21,000 compute units more than market 24's (DFlow's own
  work). Size the compute limit for it;
- the instruction's signer must be writable, as DFlow requires. The fee payer
  always is.

Do not list one pool under both market 24 and market 34 in the same
instruction; the second slot adds nothing.

### 1DEX (market 35)

Use `MarketAccounts::OneDex(markets::onedex::OneDexAccounts { ... })` for market **35** and its **8-account** layout. 1DEX pools are weighted pools; Prism trades those with two tokens at equal weights (a constant product) on SPL Token, and quotes them exactly as the program's `f64` math does. Side A is the pool's token 0, side B its token 1. An older Prism build rejects the ID with `Custom(1004)`.

```text
0  W   pool                               caller; the PoolState (432 bytes)
1      pool_authority                     caller; pool data offset 8, PDA [pool, "pool_auth_pda_seed"]
2  W   vault_a                            caller; pool data offset 121
3  W   vault_b                            caller; pool data offset 201
4  W   fee_account_a                      caller; ATA of ONEDEX_FEE_OWNER for token 0 (SPL Token)
5  W   fee_account_b                      caller; ATA of ONEDEX_FEE_OWNER for token 1 (SPL Token)
6      config                             SDK constant (ONEDEX_CONFIG)
7      1DEX program                       SDK constant
```

`ONEDEX_FEE_OWNER` (`ATowQwFzdJBJ9VFSfoNKmuB8GiSeo8foM5vRriwmKmFB`) is the program's PDA `["token_auth_pda_seed"]`. Prism trades both directions, as a direct pool, a bridge or any leg of a 3- to 5-hop route, on sized and ordered routes. A swap costs 54,000 to 57,500 compute units on 1DEX's side, so a route with a 1DEX leg needs a larger compute limit than one on a cheaper market.

### Scorch (market 36)

Use `MarketAccounts::Scorch(markets::scorch::ScorchAccounts { ... })` for market **36** and its **17-account** layout. Scorch is an exchange priced by one oracle account that its makers rewrite several times a slot: a pair trades on its own ladder of price rungs, or in two hops through USD on its assets' ladders. Prism swaps through the DFlow aggregator ([`DF1ow4tspfHX9JwWJsAb9epbkA8hmpSEAtxXy1V27QBH`](https://solscan.io/account/DF1ow4tspfHX9JwWJsAb9epbkA8hmpSEAtxXy1V27QBH)), as on market 34, and quotes the pair exactly as the pricing program does, at the slot of the transaction. 174 pairs over 45 assets were live on 2026-12-08, 132 of them between two SPL Token mints. An older Prism build rejects the ID with `Custom(1004)`.

```text
0  W   pair config                        caller; PDA ["pair_config", mint_a, mint_b, "v0"] of SCORCH_PRICING (658 bytes)
1  W   asset config A                     caller; PDA ["asset_config", mint_a, "v0"] of SCORCH_PRICING (624 bytes)
2  W   asset config B                     caller; PDA ["asset_config", mint_b, "v0"] of SCORCH_PRICING
3      oracle                             SDK constant (SCORCH_ORACLE)
4  W   vault_a                            caller; pair data offset 48
5  W   vault_b                            caller; pair data offset 114
6      mint_a                             caller; pair data offset 16
7      mint_b                             caller; pair data offset 82
8      authority                          SDK constant (SCORCH_AUTHORITY)
9      Scorch program                     SDK constant (SCORCH)
10     pricing program                    SDK constant (SCORCH_PRICING)
11     DFlow program                      SDK constant (DFLOW)
12     DFlow event authority              SDK constant (DFLOW_EVENT_AUTHORITY)
13     instructions sysvar                SDK constant
14     associated token program           SDK constant
15     Token-2022 program                 SDK constant
16     system program                     SDK constant
```

The pricing program ([`ojh19ojaKduoJZuaJADhcVGp4xt1TcdAvZmpVsCorch`](https://solscan.io/account/ojh19ojaKduoJZuaJADhcVGp4xt1TcdAvZmpVsCorch)) owns the oracle ([`HLixVmXdBqzP1sXT9au4BHcvUjDgx5ev16cEJdd9tUSM`](https://solscan.io/account/HLixVmXdBqzP1sXT9au4BHcvUjDgx5ev16cEJdd9tUSM), 4,144 bytes), the pair configs (first byte 2) and the asset configs (first byte 1). The authority ([`EHcege7dok1iYs7SxL2XzDPvhg6XzMVcx2V5SkMUurJP`](https://solscan.io/account/EHcege7dok1iYs7SxL2XzDPvhg6XzMVcx2V5SkMUurJP)) owns every vault: a mint's vault is the authority's associated token account, one for every pair of the mint.

Every account of a pair follows from its two mints. `ScorchAccounts::from_mints(mint_a, mint_b)` builds the whole slice with no account fetched, for two SPL Token mints, the only pairs Prism trades. `pair_address`, `asset_config_address` and `vault_address(mint, token_program)` give the single addresses. `ScorchPair::decode` reads the asset indexes, the mints and the vaults from a pair config the caller fetched, and `ScorchPair::accounts(pair)` builds the slice from it with both asset configs derived. Each derivation hashes, so build the struct once per pair and keep it. The decoders make no RPC call and do not check the owner: check that each fetched account is owned by the pricing program.

Mind the order of the mints. The pair's seeds name mint A then mint B, and a pair exists in one order only: the other order gives the address of an account that does not exist. The order is not a sort of the mint addresses. On the 174 pairs of 2026-12-08 (slot 479,058,691), side A is always the asset with the larger asset index, a `u16` at asset config data offset 14 (`ScorchAssetConfig::decode`; the pair holds both at offsets 14 and 80). SOL has a larger index than USDC, so that pair is `from_mints(WSOL, USDC)`. This rule is read from those accounts, not from the program. To order two mints, fetch their asset configs and compare the indexes, or derive both pair addresses and keep the one that exists.

A lookup table for Scorch holds the ten keys shared by every pair (`SCORCH_SHARED_ACCOUNTS`: slice index 3, then 8 to 16) and seven keys a pair; the asset config, the vault and the mint of an asset are shared by all of its pairs. The slice carries no token program: Prism reads it from the instruction prefix, and both mints must be SPL Token (the Token-2022 program at index 15 is there because DFlow asks for it). Prism checks the fixed keys, the owners, the sizes, and the mints, vaults and asset configs against the pair; the pricing program checks the three PDAs itself. The instruction's signer must be writable, as DFlow requires. The fee payer always is. The slice names the instructions sysvar but no vote account, so the transaction can ride a Jito bundle.

Prism trades both directions, as a direct pool, a bridge or any leg of a 3- to 5-hop route, on sized and ordered routes. The makers move the oracle several times a slot and every swap rewrites its asset configs, so a price read off chain holds for its own slot at most. A swap through DFlow costs about 96,000 to 103,000 compute units at one price rung, plus about 560 for each further rung and 1,500 for each bump step of the three PDA searches (0 to 9 a pair). The pricing program also hashes a receipt whose length falls as the top-level instruction names more accounts: the full cost holds up to 28 accounts, and the swap is about 18,500 cheaper from 29, 37,000 from 47 and 47,000 from 65. Size the compute limit for it.

### Denali (market 37)

Use `MarketAccounts::Denali(markets::denali::DenaliAccounts { ... })` for market **37** and its **9-account** layout. Denali is a market maker's pool, one per pair of mints, priced by an oracle account the maker rewrites about every slot; Prism quotes it exactly as the program does, at the slot of the transaction. Side A is the pool's first mint, side B its second (USDC on every pool live on 2026-12-08). An older Prism build rejects the ID with `Custom(1004)`.

```text
0  W   pool                               caller; PDA ["market", mint_a, mint_b] of Denali (517 bytes)
1      mint_a                             caller; pool data offset 72
2      mint_b                             caller; pool data offset 104
3  W   vault_a                            caller; pool data offset 136
4  W   vault_b                            caller; pool data offset 168
5      oracle                             caller; PDA ["oracle", pool] of DENALI_ORACLE_PROGRAM
6      config                             SDK constant (DENALI_CONFIG)
7      event authority                    SDK constant (DENALI_EVENT_AUTHORITY)
8      Denali program                     SDK constant
```

`DenaliPool::decode` reads the mints and vaults from a pool account the caller fetched, and `DenaliPool::accounts` builds the slice with the oracle derived (`oracle_address`); `pool_address` gives the pool of a pair. The slice carries no token program: Prism reads both from the instruction prefix. Side A may be SPL Token or Token-2022 (plain, or a zero-rate fee config); Prism leaves out a pool with a Token-2022 side B. Denali's swap checks the oracle address itself, so a wrong oracle fails the whole instruction, not just the pool. The leg names no vote account and no instructions sysvar, so the transaction can ride a Jito bundle.

Prism trades both directions, as a direct pool, a bridge or any leg of a 3- to 5-hop route, on sized and ordered routes. A swap with side A in costs about 30,000 compute units on Denali's side plus under 1,100 for each price level it fills; with side B in, about 31,000 plus 7,000 to 11,000 for each level. A sized route reserves the most a swap up to the pool's size limit could cost, so a route with a Denali leg needs a larger compute limit than one on a cheaper market.

### Deriverse (market 38)

Use `MarketAccounts::Deriverse(markets::deriverse::DeriverseAccounts { ... })` for market **38** and its **13-account** layout. A Deriverse spot instrument trades an asset (side A) against a currency (side B) on one constant-product pool and one limit-order book; Prism quotes it exactly as the program's `f64` math does, at the slot of the transaction. Three instruments were live on 2026-12-08, each against USDC: [SOL](https://solscan.io/account/8Wk2L1yDovBJifCN1o86X7g7pDcqLau39m6tEsJ9Sheh), [USDT](https://solscan.io/account/H7o7KCr5n3whqcPsPkeCPWrzivKrarqzidD3kt8fijvB) and [cbBTC](https://solscan.io/account/3vzgUvXqpqdKH55R4xVcAbThoXt5xusVLojquA3s1YHh). An older Prism build rejects the ID with `Custom(1004)`.

```text
0  W   instrument                         caller; spot PDA of tag 7 (2,344 bytes)
1      asset mint                         caller; instrument data offset 416
2      currency mint                      caller; instrument data offset 448
3  W   asset vault                        caller; asset token state data offset 40
4  W   currency vault                     caller; currency token state data offset 40
5  W   bids tree                          spot PDA of tag 14
6  W   bid orders                         spot PDA of tag 16
7  W   asks tree                          spot PDA of tag 15
8  W   ask orders                         spot PDA of tag 17
9  W   lines                              spot PDA of tag 18
10 W   maps                               caller; instrument data offset 352
11 W   client infos                       spot PDA of tag 12
12     Deriverse program                  SDK constant
```

A spot PDA has two seeds under the Deriverse program: 16 bytes holding the version (1), the tag, the asset token id and the currency token id (each a `u32`, little endian), then `DERIVERSE_AUTHORITY` ([`5QLXhNtkVUEtCyzZ6C1iAavT2x6c6t6LdJcSwVnqWEii`](https://solscan.io/account/5QLXhNtkVUEtCyzZ6C1iAavT2x6c6t6LdJcSwVnqWEii), the program's PDA `["ndxnt"]`). `spot_address` derives one and `instrument_address` gives the instrument of a pair of token ids. The token ids are at instrument data offsets 12 and 16.

Each mint has one vault, shared by every instrument that trades the mint. It is named by the mint's token state account (88 bytes), at `token_state_address(mint)`: a PDA of two seeds, the mint's first 28 bytes followed by the version (`u32`, little endian), then `DERIVERSE_AUTHORITY`. `DeriverseTokenState::decode` reads the mint (offset 8), the vault (offset 40) and the token id (offset 72) from its data.

To build a slice, fetch the instrument and the two token state accounts. `DeriverseInstrument::decode` reads the token ids, the mints and the maps account, and `DeriverseInstrument::accounts_with_token_states` checks both token states against the instrument and returns the `DeriverseAccounts` with the six book PDAs derived. `DeriverseInstrument::accounts` does the same from two vault keys the caller already holds. Each derivation hashes, so build the struct once per instrument and keep it. The decoders make no RPC call and do not check the owner: check that each fetched account is owned by Deriverse.

The slice carries no token program: Prism reads both from the instruction prefix, and both mints must be SPL Token. A lookup table for an instrument holds the 12 keys of the slice and the program; the authority is no account of the slice or of the swap. Prism checks the instrument, the mints, the lines and both order lists; Deriverse's swap checks the vaults, the trees, the maps and the client infos itself, so a wrong one of those fails the whole instruction, not just the pool. The swap needs no Deriverse client account for the signer. The leg names no vote account and no instructions sysvar, so the transaction can ride a Jito bundle.

Prism trades both directions, as a direct pool, a bridge or any leg of a 3- to 5-hop route, on sized and ordered routes. Past its price bound (the market price plus or minus 1/8, or 1/16 on an instrument of similar assets such as USDT against USDC) Deriverse takes only part of an input; Prism never sends more than the swap takes. A swap costs about 24,000 to 37,000 compute units on Deriverse's side, plus up to 1,300 for each book line and up to 2,900 for each order it fills, so a route with a Deriverse leg needs a larger compute limit than one on a cheaper market.

### Token Swap family (markets 39 to 41)

Use `MarketAccounts::SplTokenSwap`, `MarketAccounts::OrcaTokenSwapV1` or `MarketAccounts::OrcaTokenSwapV2`, each with a `markets::token_swap::TokenSwapAccounts { ... }`, for markets **39**, **40** and **41** and their **7-account** layout. The three programs run the same SPL Token Swap code (a constant-product or stable curve, 324-byte `SwapV1` pool); the variant only picks the program the slice ends with. An older Prism build rejects these IDs with `Custom(1004)`.

```text
0      pool                               caller; owned by the market's program (324 bytes)
1      authority                          create_program_address([pool, [nonce]], program), nonce at pool data offset 2
2  W   vault A                            caller; pool data offset 35
3  W   vault B                            caller; pool data offset 67
4  W   pool mint                          caller; pool data offset 99 (the LP mint)
5  W   fee account                        caller; pool data offset 195
6      Token Swap program                 SDK constant of the variant
```

The authority is a program address with the pool's own nonce, not a PDA search: derive it with `create_program_address`. The swap mints the owner fee as LP tokens into the fee account; on Orca v1 the fee rate is zero and the fee account of some pools is closed on chain, and the swap still works with the closed key. Both mints must be SPL Token; Prism reads the token programs from the instruction prefix.

Prism trades a constant-product pool on every route: as a direct pool, a bridge or any leg of a 3- to 5-hop route, sized or ordered, both directions. It also trades the stable and constant price pools whose form it knows on each program: constant price on SPL Token Swap and Orca v1, stable on Orca v1, and stable on Orca v2 without an owner fee. A sized route skips such a pool past Prism's range: a price above 2^32, an amplification above 1,000, a stable pool's vaults under 2^16, at 2^52 or more, or more than 2^12 apart, and an LP supply at 2^63 or more when the pool charges an owner fee. A stable swap costs more than a constant-product one: Prism budgets about 55,000 (Orca v1) or 67,000 (Orca v2) compute units plus 7,000 to 8,700 per round of the curve's invariant, and about 35,000 more with Orca v1's owner fee; each stable quote of the sized walk costs 12,000 to 15,000. A route with a stable leg needs a larger compute limit (400,000 or more lets the walk reach the best size on most pools). On a sized route Prism also skips another curve (the offset curve, Orca v2's constant price, an Orca v2 stable pool with an owner fee), a pool with a Token-2022 vault, a pool that charges an owner fee while its fee account is closed (the swap would fail), and a pool whose trade and owner fees together pass 1% (no live constant-product pool charges more than 0.3%); an ordered sized route with such a pool fails with `Custom(3012)`. The fixed-amount route reads no pool and takes every curve. The swap may take a few atoms less than the input, since the curve rounds the output's reserve up and then cuts the input back to the least amount that reaches it; the atoms left stay in the signer's account. A swap costs about 15,000 to 28,000 compute units without an owner fee (Orca v1's pools) and about 35,000 to 66,000 with one (most SPL Token Swap and Orca v2 pools), more on larger reserves and, with an owner fee, on larger inputs, so a route with such a leg needs a larger compute limit than one on a cheaper market.

### Pump bonding curve (market 42)

Use `MarketAccounts::PumpfunCurve(markets::pumpfun::PumpfunCurveAccounts { ... })` for market **42** and its **17-account** layout: a Pump coin before its PumpSwap pool exists. **Fixed-amount routes only** (`fixed_amount`): an unordered menu leaves the curve out, and a sized ordered route through one reads as no profit. An older Prism build rejects the ID with `Custom(1004)`.

```text
0      global                             SDK constant
1      base mint (the coin)               caller
2      quote mint                         caller; WSOL's mint on a SOL curve
3      base token program                 caller
4      quote token program                caller
5  W   bonding curve                      caller; `curve_address(base_mint)`
6  W   curve base vault                   caller; the curve's ATA of the coin
7  W   curve quote vault                  caller; the curve's ATA of the quote mint (address checked, need not exist on a SOL curve)
8  W   user                               caller; must equal `FindArbParams.signer`
9  W   user base token account            caller
10 W   user quote token account           caller
11 W   user volume accumulator            caller; `curve_user_volume_accumulator(user)`
12     fee config                         SDK constant
13 W   buyback fee recipient              caller; see below
14     system program                     SDK constant
15     event authority                    SDK constant
16     bonding curve program              SDK constant
```

The curve's data holds its quote mint at offset 83: all zeros is SOL, any other key is a token, which can be another coin. The data does not name the coin itself: derive the curve from the mint. The buyback fee recipient is one of the eight wallets the program's global account lists; on a token curve pass that wallet's ATA of the quote mint, which must exist.

A SOL curve trades native lamports. Prism unwraps a buy's input from the signer's WSOL account and wraps a sell's output back into it, so the route still starts and ends in WSOL. The signer's first trade on the program creates its volume account and pays its rent (682,375 lamports on 2026-12-24): on a sell the rent comes out of what Prism measures as output, so do one trade ahead or leave room for it.

The swap fails, and the transaction with it, on a complete curve (the coin moved to PumpSwap; `complete` is the byte at data offset 48) and on a cashback coin (byte 82). A leg costs about 55,000 to 70,000 compute units with Prism's own work.

### Tessera

```text
0      global_authority                   caller
1  W   pool                               caller
2  W   mint_a_vault                       caller
3  W   mint_b_vault                       caller
4      mint_a                             caller
5      mint_b                             caller
6      instructions sysvar                SDK constant
7      Tessera program                    SDK constant
8      BAT state                          SDK constant
9      tick state                         SDK constant
```

Tessera uses the public opcode `0x10` path with 14 CPI accounts. The SDK emits the
10-account Prism slice, automatically appending readonly BAT and tick state.
BAT, tick, and global state affect
profile selection and fees. The instructions sysvar is quote-critical because
Tessera scans top-level instruction program ids to determine whether its pool fee is waived. The
alternate router-profile opcode `0x11` is intentionally not part of Prism's adapter contract.

The caller is responsible for using the correct dynamic pool, vault, mint, token program, tick/bin array, side-table, fee, and optional sentinel accounts for the selected market.

## Common On-chain Errors

These are Prism `Custom(u32)` errors callers commonly see after simulating or sending a `find_arb` instruction. Solana logs the same value in hexadecimal as `custom program error: 0x...`.

Instruction, account, and pool layout errors:

- `Custom(1001)` / `0x3e9` / `InvalidFlags`: a reserved flag bit (4 to 7) is set.
- `Custom(1004)` / `0x3ec` / `InvalidMarketId`: a market ID the deployed Prism does not know.
- `Custom(1005)` / `0x3ed` / `MarketTokenProgramVariantMismatch`: a market ID selects the SPL Token or Token-2022 variant that does not match the pool's mints. The SDK's automatic variant selection avoids it when the supplied token programs are correct.
- `Custom(1006)` / `0x3ee` / `TooManyDlmmPools`: more than 8 Meteora DLMM pools in one instruction.
- `Custom(1008)` / `0x3f0` / `InvalidExtraFeeBps`: the enabled extra fee rate is outside `1..=8999`.
- `Custom(1009)` / `0x3f1` / `InvalidOrderedRoute`: an ordered route is not 2 to 5 pools (up to 6 with `fixed_amount`) connected in order from `base` back to `base`.
- `Custom(1010)` / `0x3f2` / `InvalidFixedAmountRoute`: a fixed-amount route has a zero amount or a market outside the fixed-amount list. A fixed amount without `ordered_route` or `fail_if_no_profit` fails with 1001.

- `Custom(2000)` / `0x7d0` / `NotEnoughAccounts`: the account list is shorter than the declared market layouts require.
- `Custom(2012)` / `0x7dc` / `UnsupportedBaseMint`: the submitted base mint is not WSOL, USDC, USDT, or USD1.
- `Custom(2013)` / `0x7dd` / `InvalidRouteTokenAccount`: a submitted `route_mints[].user_ata` is missing, uninitialized, malformed, or owned by a different token program. Refresh it after closing/recreating the account, and supply its matching SPL Token or Token-2022 program.
- `Custom(2014)` / `0x7de` / `InvalidSignerBaseTokenAccount`: the submitted base token account is missing, uninitialized, malformed, or has a different mint from `base.mint`.
- `Custom(2015)` / `0x7df` / `InvalidFlashloanVaultAccount`: the canonical flashloan vault account is missing, uninitialized, malformed, or has a different mint from `base.mint`.
- `Custom(2016)` / `0x7e0` / `DuplicateRouteMint`: two `route_mints` entries resolve to the same mint, or one resolves to `base.mint`.
- `Custom(2017)` / `0x7e1` / `InvalidExtraFeeAccount`: the extra recipient is invalid, frozen, readonly, has the wrong mint or token program, or aliases the signer base account or Prism settlement destination.
- `Custom(3000)` / `0xbb8` / `PoolOwnerMismatch`: a pool account is not owned by the expected DEX program, usually because the market variant does not match the pool.
- `Custom(3001)` / `0xbb9` / `PoolDataSize`: a pool account is too short for the expected layout, or the supplied account is stale/wrong for that market.
- `Custom(3003)` / `0xbbb` / `PoolMintMismatch`: a pool's endpoint mints do not match the submitted base mint and route mint set.
- `Custom(3005)` / `0xbbd` / `BinArrayOutOfRange`: a Meteora DLMM walk exhausted the supplied bin arrays.
- `Custom(3008)` / `0xbc0` / `TickArrayWindowStale`: a CLMM tick-array window is stale for the pool's current tick.
- `Custom(3009)` / `0xbc1` / `TickArrayDirectionDead`: a CLMM pool has no initialized tick arrays on one side, so that direction cannot be executed.
- `Custom(3010)` to `Custom(3013)` / `0xbc2` to `0xbc5`: an unsupported Token-2022 mint or extension, a transfer hook, an unsupported pool configuration, or an active transfer fee on a market that does not price it.

In an unordered menu, 3002, 3006 and 3008 to 3013 do not fail the instruction: Prism leaves the pool out and logs `skip pool` (see [Pools Prism Leaves Out](#pools-prism-leaves-out)). They fail an ordered route.

Arb outcome and execution errors:

- `Custom(5000)` / `0x1388` / `NoProfit`: Prism found no profitable route. This reverts only when `fail_if_no_profit = true`; otherwise the instruction can succeed as a no-op.
- `Custom(5004)` / `0x138c` / `Unprofitable`: the strict post-swap actual-profit gate failed after execution checks.
- `Custom(5005)` / `0x138d` / `SwapCpiFailed`: a downstream DEX CPI failed; inspect the transaction logs for the DEX-level cause.
- `Custom(5006)` / `0x138e` / `FeeShortfall`: the signer's base ATA cannot cover the required principal and fee transfers after the swaps.
- `Custom(5007)` / `0x138f` / `OutsideGsrScope`: an internal guard for a route Prism cannot size. Unsupported cases are left out or read as no profit before it, so this should not occur; report it with the transaction.

## Build Errors

`BuildError` is a client-side construction error. It means the SDK refused to build an instruction that Prism would reject or that the SDK cannot represent.

| Error | When | Notes |
| --- | --- | --- |
| `UnsupportedBaseMint(pubkey)` | The `base.mint` is not WSOL, USDC, USDT, or USD1, or the base token program is not SPL Token. | Choose one of Prism's supported settlement base mints. |
| `UnsupportedFlashloanBaseMint(pubkey)` | `flashloan = true` and the `base.mint` is not WSOL or USDC. | Disable flashloan for USDT/USD1 routes, or use a WSOL/USDC base mint with an initialized and funded Prism vault. |
| `RouteMintCountOverflow(count)` | `route_mints.len()` does not fit the `u8` count field in the instruction data. | This is the wire-format ceiling, not a routing-size recommendation. Real transactions should hit account, byte, or compute budgets first. |
| `MissingRouteMints` | `route_mints` is empty. | Prism needs at least one route mint header to map pool endpoints to user token accounts. Add one `MintAccount` for each target or bridge mint used by the pool graph. |
| `BaseMintInRouteMints(pubkey)` | A route mint entry repeats `base.mint`. | The base mint is already represented by `FindArbParams.base`; remove it from `route_mints`. |
| `DuplicateRouteMint(pubkey)` | The same route mint appears more than once. | Deduplicate by mint pubkey and keep the matching token program plus user ATA in the remaining `MintAccount`. |
| `MissingPools` | `pools` is empty. | Add at least one `MarketAccounts` variant. The SDK does not infer pools from mints or route intent. |
| `InvalidOrderedRoutePoolCount(count)` | `ordered_route` is true and a nonempty pool list has fewer than 2 entries or more than 5 (6 with `fixed_amount`). | Submit 2–5 pools in route order, or up to 6 with `fixed_amount`. |
| `FixedAmountRequiresOrderedRouteAndFloor` | `fixed_amount` is set without `ordered_route` or without `fail_if_no_profit`. | Set both; a fixed amount is an ordered route under the mandatory profit floor. |
| `ZeroFixedAmount` | `fixed_amount` is `Some(0)`. | Send a nonzero input amount. |
| `PoolCountOverflow(count)` | `pools.len()` does not fit the `u8` count field in the instruction data. | This is the wire-format ceiling, not a routing-size recommendation. Real transactions should hit account, byte, or compute budgets first. |
| `UnsupportedMarketId(byte)` | `markets::MarketId::try_from(byte)` received a byte outside the SDK's supported market id range. | This does not occur when building with typed `MarketAccounts` variants, because the variant supplies the market id. |
| `UnsupportedMarketTokenProgram { market, token_program }` | A unified market struct contains a token program other than SPL Token or Token-2022. | Supply the actual owner program of each endpoint mint. |
| `UnsupportedMarketTokenProgramPair { market, token_program_a, token_program_b }` | The individual programs are recognized, but that market does not support the orientation. | Currently this guards AlphaQ, which supports SPL/SPL and Token-2022-left/SPL-right only. |
| `InvalidPoolData { market }` | `MeteoraDlmmProPool::decode` received data that is too short or does not start with the pool discriminator. | Pass the data of an account owned by the DLMM Pro program. |
| `UnsupportedPoolState { market, reason }` | `MeteoraDlmmProPool::accounts` was called on a pool Prism leaves out or cannot trade. | Drop the pool from the menu. See [Pools the SDK refuses](#pools-the-sdk-refuses). |
| `AddressDerivationFailed { market }` | No program address exists for the seeds. | Not expected for a real pool address. |
| `InvalidExtraFeeBps` | An enabled extra fee is outside `1..=8999`. | Use `extra_fee: None` to disable it. |
| `InvalidExtraFeeAccount` | The extra recipient aliases the signer base account or Prism settlement destination. | Supply a distinct base-mint token account. |

The SDK does not validate account existence, token account ownership, pool state (except for Meteora DLMM Pro pools built from their account data), pool endpoint mints, route profitability, lookup table fit, compute budget, or transaction account-lock count. Those checks belong to the caller's indexer, simulator, transaction builder, or Prism itself.

### Byreal dynamic fees

Use `MarketAccounts::ByrealDynamic(ByrealDynamicAccounts { clmm, token0_pyth_oracle,
token1_pyth_oracle })` for pools with `decay_fee_flag & 0x10 != 0`. `clmm` is the
existing `ByrealClmmAccounts` struct, including both endpoint token programs.
This always emits market **29** and **17 accounts**, including for SPL/SPL pools.
The first 15 slots are the mint-aware CLMM layout; the final two are read-only
Pyth PriceUpdateV2 accounts in pool token0/token1 order, independent of direction.

Both token programs are checked. Callers resolve oracle accounts matching the
pool's feed IDs and ensure they are updated; the SDK does not fetch pool/oracle
state. Prism validates the oracle identity and freshness on chain. Existing
`ByrealClmm` selection continues emitting legacy 13/14 and cannot represent
dynamic-fee pools.

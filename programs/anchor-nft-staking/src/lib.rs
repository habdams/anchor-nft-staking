#![allow(unexpected_cfgs, deprecated, ambiguous_glob_reexports)]

pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("5Y27oQm4eb8njVu9awkQzotYA7fZChjCDLVVQUpUTUXq");

#[program]
pub mod anchor_core_staking {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        rewards_bps: u16,
        freeze_period: u16,
    ) -> Result<()> {
        ctx.accounts.initialize(
            rewards_bps,
            freeze_period,
            ctx.bumps.rewards_mint,
            ctx.bumps.config,
        )
    }

    pub fn stake(ctx: Context<Stake>) -> Result<()> {
        ctx.accounts.stake(ctx.bumps.update_authority)
    }
}

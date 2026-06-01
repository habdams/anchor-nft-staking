use anchor_lang::prelude::*;

declare_id!("Cku5usW12ykeMjH4nRNitmeqXB9RD8jTXxrNGMPWvLWr");

#[program]
pub mod anchor_nft_staking {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

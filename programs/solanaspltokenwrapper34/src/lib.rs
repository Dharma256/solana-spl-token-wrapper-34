//! Solana_Spl_Token_Wrapper_34
//! A (2, 3) Transfer smart contract for solana-spl-token-wrapper-34
//! Generated for Dharma256

use anchor_lang::prelude::*;

#[program]
pub mod solanaspltokenwrapper34 {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
    ) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.owner = ctx.accounts.owner.key();
        state.count = 0;
        Ok(())
    }

    pub fn transfer(
        ctx: Context<Transfer>,
        value: u64,
    ) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.count += value;
        msg!("{}: {}", "transfer", value);
        Ok(())
    }
}

#[account]
pub struct State {
    pub owner: Pubkey,
    pub count: u64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + 32 + 8,
    )]
    pub state: Account<'info, State>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Transfer<'info> {
    #[account(mut)]
    pub state: Account<'info, State>,
}

use anchor_lang::prelude::*;
pub mod constants;
pub mod instructions;
pub mod state;

pub use instructions::*;
pub use state::*;
declare_id!("JVt9MCfQc9EpavXPjRB4U9mJrAMv9M8qegyRpsDxPPo");

#[program]
pub mod swap {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

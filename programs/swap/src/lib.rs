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

    pub fn make_offer(
        ctx: Context<MakeOffer>,
        id: u64,
        offered_amount: u64,
        exchange_amount: u64,
    ) -> Result<()> {
        send_offer_tokens_to_vault(&ctx, offered_amount)?;
        save_offer(ctx, id, exchange_amount)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

use anchor_lang::prelude::*;
pub mod constants;
pub mod instructions;
pub mod state;

pub use instructions::*;
pub use state::*;
declare_id!("EaZN1uidRe1PbW4vDf5Ad1TnfmFTH6ysjpkXkUq4KxFX");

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

    pub fn take_offer(ctx: Context<TakeOffer>) -> Result<()> {
        send_tokens_to_maker(&ctx)?;
        withdraw_and_close_vault(ctx)?;
        Ok(())
    }
}


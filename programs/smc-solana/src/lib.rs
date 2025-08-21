#![allow(unexpected_cfgs)]

pub mod states;
pub mod instructions; 

pub use states::*; 
pub use instructions::*; 

use anchor_lang::prelude::*;

declare_id!("F6AwnA68BH1hSfNi7YtDDW1xJ6a8ucjp1bkTsG5gL4wh");

#[program]
pub mod smc_solana {
    use super::*;

    pub fn token_vault_initialize(ctx: Context<InitializeVault>) -> Result<()> {
        // token_vault::initialize(ctx); 
        let _ = crate::instructions::token_vault::initialize(ctx);
        Ok(())
    }

    pub fn token_vault_transfer_in()
}

#[derive(Accounts)]
pub struct Initialize {}

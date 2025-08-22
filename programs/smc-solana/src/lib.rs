#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

use states::*; 
use instructions::*; 

pub mod constants; 
pub mod instructions; 
pub mod states; 

declare_id!("F6AwnA68BH1hSfNi7YtDDW1xJ6a8ucjp1bkTsG5gL4wh");

#[program]
pub mod smc_solana {
    use super::*;

    // pub fn token_vault_initialize(ctx: Context<InitializeVault>) -> Result<()> {
    //     token_vault::initialize(ctx);
    //     Ok(())
    // }

    // pub fn token_vault_transfer_in(ctx: Context<TransferAccounts>, amount: u64) -> Result<()> {
    //     token_vault::transfer_in(ctx, amount); 
    //     Ok(())
    // }

    // pub fn token_vault_transfer_out(ctx: Context<TransferAccounts>, amount: u64) -> Result<()> {
    //     token_vault::transfer_out(ctx, amount);
    //     Ok(())
    // }
    
    pub fn create_address_info(
        ctx: Context<CreateAddressInfo>, 
        name: String, 
        house_name: u8, 
        street: String, 
        city: String, 
    ) -> Result<()> {
        instructions::account_data::create_address_info(ctx, name, house_name, street, city)
    }
}

#[derive(Accounts)]
pub struct Initialize {}

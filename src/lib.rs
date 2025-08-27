#![no_std]

use pinocchio::{
    account_info::AccountInfo, 
    entrypoint, 
    nostd_panic_handler, 
    program_error::ProgramError, 
    pubkey::Pubkey, 
    ProgramResult
};

entrypoint!(process_instruction);
nostd_panic_handler!();

mod instructions;
use instructions::*;

fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    match instruction_data.split_first() {
        Some((Increment::DISCRIMINATOR, _)) => Increment::try_from(accounts)?.process(program_id),
        Some((GetCount::DISCRIMINATOR, _)) => GetCount::try_from(accounts)?.process(program_id),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}
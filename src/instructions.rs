use core::convert::TryFrom;
use pinocchio::{
    account_info::AccountInfo, 
    program_error::ProgramError, 
    pubkey::Pubkey,
    ProgramResult
};
use pinocchio_log::log;

/// For simplicity, we'll store the count in the first 8 bytes of account data.
pub struct Counter<'a> {
    pub account: &'a AccountInfo,
}

impl<'a> Counter<'a> {
    pub fn get(&self) -> u64 {
        let data = self.account.try_borrow_data().unwrap();
        let bytes: [u8; 8] = data[0..8].try_into().unwrap();
        u64::from_le_bytes(bytes)
    }

    pub fn set(&self, value: u64) {
        let mut data = self.account.try_borrow_mut_data().unwrap();
        data[0..8].copy_from_slice(&value.to_le_bytes());
    }
}

pub struct Increment<'a> {
    pub counter: Counter<'a>,
    pub authority: &'a AccountInfo,
}

impl<'a> TryFrom<&'a [AccountInfo]> for Increment<'a> {
    type Error = ProgramError;

    fn try_from(accounts: &'a [AccountInfo]) -> Result<Self, Self::Error> {
        let [counter_account, authority_account] = accounts else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        Ok(Self {
            counter: Counter { 
                account: counter_account, 
            },
            authority: authority_account,
        })
    }
}

impl<'a> Increment<'a> {
    pub const DISCRIMINATOR: &'a u8 = &0;

    fn validate(&self, program_id: &Pubkey) -> ProgramResult {
        let acc = self.counter.account;

        // ownership check (highest risk)
        if acc.owner() != program_id {
            return Err(ProgramError::IncorrectProgramId);
        }
        // must not be executable
        if acc.executable() {
            return Err(ProgramError::InvalidAccountData);
        }
        // must be writable for mutation
        if !acc.is_writable() {
            return Err(ProgramError::InvalidAccountData);
        }
        // authority must sign
        if !self.authority.is_signer() {
            return Err(ProgramError::MissingRequiredSignature);
        }
        Ok(())
    }

    pub fn process(&self, program_id: &Pubkey) -> ProgramResult {
        self.validate(program_id)?;
        let current = self.counter.get();
        let next = current.checked_add(1).ok_or(ProgramError::InvalidInstructionData)?;
        self.counter.set(next);
        Ok(())
    }
}

pub struct GetCount<'a> {
    pub counter: Counter<'a>,
}

impl<'a> TryFrom<&'a [AccountInfo]> for GetCount<'a> {
    type Error = ProgramError;

    fn try_from(accounts: &'a [AccountInfo]) -> Result<Self, Self::Error> {
        let [counter_account] = accounts else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        Ok(Self {
            counter: Counter { 
                account: counter_account, 
            },
        })
    }
}

impl<'a> GetCount<'a> {
    pub const DISCRIMINATOR: &'a u8 = &1;

    fn validate(&self, program_id: &Pubkey) -> ProgramResult {
        let acc = self.counter.account;

        // ownership + non-executable checks for safety
        if acc.owner() != program_id {
            return Err(ProgramError::IncorrectProgramId);
        }
        if acc.executable() {
            return Err(ProgramError::InvalidAccountData);
        }
        Ok(())
    }

    pub fn process(&self, program_id: &Pubkey) -> ProgramResult {
        self.validate(program_id)?;
        let value = self.counter.get();
        log!("Current count: {}", value);
        Ok(())
    }
}
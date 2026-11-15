use solana_program::{
    account_info::AccountInfo, entrypoint::entrypoint, entrypoint::ProgramResult, pubkey::Pubkey,
};

// This macro defines the program's entrypoint
entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    Ok(())
}

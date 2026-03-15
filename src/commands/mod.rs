mod asm;
mod meta;

use crate::types::Command;

pub fn commands() -> Vec<Command> {
    meta::commands()
        .into_iter()
        .chain(asm::commands())
        .collect()
}

use std::fmt::Write;

use capstone::Syntax;
use hexpatch_keystone::{OptionType, OptionValue};
use poise::serenity_prelude::MessageBuilder;

use crate::arch::Arch;
use crate::error::Error;
use crate::types::{Command, Context};

fn build_output(inner: &str, arch: &Arch) -> Option<String> {
    (!inner.is_empty()).then(|| {
        MessageBuilder::new()
            .push_codeblock(inner.trim_end(), Some(arch.highlight_lang()))
            .build()
    })
}

#[poise::command(prefix_command, aliases("a", "asm"))]
async fn assemble(
    ctx: Context<'_>,
    #[string] arch: Arch,
    #[rest] asm: String,
) -> Result<(), Error> {
    let result = {
        let ks = arch.keystone();
        if arch == Arch::X86 {
            _ = ks.option(OptionType::SYNTAX, OptionValue::SYNTAX_INTEL);
        }
        let max_ins_len = asm.split(';').map(|s| s.trim().len()).max().unwrap_or(0);
        let mut inner = String::new();
        let mut offset = 0usize;

        for i in asm.split(';').map(|s| s.trim()) {
            match ks.asm(i.to_owned(), 0) {
                Ok(asm) => {
                    let opcodes = asm.bytes.iter().fold(String::new(), |mut output, b| {
                        _ = write!(output, "{b:02x} ");
                        output
                    });
                    inner.push_str(&format!(
                        "{:<max_ins_len$}  ; +{} = {}\n",
                        i,
                        offset,
                        opcodes.trim_end()
                    ));
                    offset += asm.bytes.len();
                }
                Err(_) => {
                    inner.push_str(&format!("{:<max_ins_len$}  ; failed to assemble\n", i));
                }
            }
        }
        build_output(&inner, &arch)
    };

    match result {
        None => ctx.say("No instructions could be assembled.").await?,
        Some(content) => ctx.say(content).await?,
    };

    Ok(())
}

#[poise::command(prefix_command, aliases("d", "disas"))]
async fn disassemble(
    ctx: Context<'_>,
    #[string] arch: Arch,
    #[rest] disasm: String,
) -> Result<(), Error> {
    let result = {
        let mut cs = arch.capstone();
        if arch == Arch::X86 {
            _ = cs.set_syntax(Syntax::Intel);
        }
        let disasm = disasm.replace("0x", "").replace([' ', ';'], "");

        match hex::decode(&disasm) {
            Err(_) => Err("Invalid opcodes."),
            Ok(bytes) => match cs.disasm_all(&bytes, 0) {
                Err(_) => Err("Could not disassemble the given opcodes. Are the opcodes valid?"),
                Ok(insns) => {
                    let max_mnemonic_len = insns
                        .iter()
                        .filter_map(|i| i.mnemonic())
                        .map(|m| m.len())
                        .max()
                        .unwrap_or(0);
                    let max_op_str_len = insns
                        .iter()
                        .filter_map(|i| i.op_str())
                        .map(|o| o.len())
                        .max()
                        .unwrap_or(0);
                    let mut inner = String::new();
                    let mut offset = 0usize;

                    for i in insns.iter() {
                        let mnemonic = i.mnemonic().unwrap_or("");
                        let op_str = i.op_str().unwrap_or("");
                        let opcodes = i.bytes().iter().fold(String::new(), |mut output, b| {
                            _ = write!(output, "{b:02x} ");
                            output
                        });
                        inner.push_str(&format!(
                            "{:<max_mnemonic_len$} {:<max_op_str_len$}  ; +{} = {}\n",
                            mnemonic,
                            op_str,
                            offset,
                            opcodes.trim_end()
                        ));
                        offset += i.bytes().len();
                    }
                    Ok(build_output(&inner, &arch))
                }
            },
        }
    };

    match result {
        Err(e) => ctx.say(e).await?,
        Ok(None) => ctx.say("No instructions could be disassembled.").await?,
        Ok(Some(content)) => ctx.say(content).await?,
    };

    Ok(())
}

pub fn commands() -> [Command; 2] {
    [assemble(), disassemble()]
}

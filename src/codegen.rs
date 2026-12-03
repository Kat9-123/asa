//! Generate a vec of executable words from a vector of tokens

use std::fmt::Display;

use crate::{
    asm_error, asm_warn, terminate,
    tokens::{Token, TokenVariant},
};


pub trait Word: Sized + Display + Clone + Copy {
    const MAX_VALUE: usize;
    const BYTE_LENGTH: usize;
    const IO_ADDR: usize;
    const DEBUG_ADDR: usize;

    fn from_int(value: i32) -> Option<Self>;
    fn from_bytes(bytes: &[u8]) -> Self;
    fn from_string(s: &str) -> Option<Self>;
    fn push_bytes(self, out: &mut Vec<u8>);
    fn to_usize(self) -> usize;
    fn to_char(self) -> char;
    fn to_int_string(self) -> String;
    fn wrapping_sub(self, other: Self) -> Self;
    fn leq(self) -> bool;
}

impl Word for u8 {
    const MAX_VALUE: usize = 0xFF;
    const BYTE_LENGTH: usize = 1;
    const IO_ADDR: usize = 0xFF;
    const DEBUG_ADDR: usize= 0xFE;

    fn from_int(value: i32) -> Option<Self> {
        if value < -0xFF || value > 0xFF {
            return None
        }
        Some(value as u8)
    }

    fn from_bytes(bytes: &[u8]) -> Self {
        bytes[0]
    }
    fn from_string(s: &str) -> Option<Self> {
        s.parse().ok()
    }
    fn push_bytes(self, out: &mut Vec<u8>) {
        out.push(self);
    }
    fn to_usize(self) -> usize {
        self as usize
    }
    fn to_char(self) -> char {
        self as char
    }
    fn to_int_string(self) -> String {
        (self as i8).to_string()
    }
    fn wrapping_sub(self, other: Self) -> Self {
        u8::wrapping_sub(self, other)
    }
    fn leq(self) -> bool {
        (self as i8) <= 0
    }
}

impl Word for u16 {
    const MAX_VALUE: usize = 0xFFFF;
    const BYTE_LENGTH: usize = 2;
    const IO_ADDR: usize = 0xFF;
    const DEBUG_ADDR: usize = 0xFE;

    fn from_int(value: i32) -> Option<Self> {
        if value < -0xFFFF || value > 0xFFFF {
            return None
        }
        Some(value as u16)
    }



    fn from_bytes(bytes: &[u8]) -> Self {
        u16::from_be_bytes([bytes[0], bytes[1]])
    }
    fn from_string(s: &str) -> Option<Self> {
        s.parse().ok()
    }
    fn push_bytes(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_be_bytes());
    }
    fn to_usize(self) -> usize {
        self as usize
    }
    fn to_char(self) -> char {
        self as u8 as char
    }
    fn to_int_string(self) -> String {
        (self as i16).to_string()
    }
    fn wrapping_sub(self, other: Self) -> Self {
        u16::wrapping_sub(self, other)
    }
    fn leq(self) -> bool {
        (self as i16) <= 0
    }
}


/// Returns both a list of executable words AND their corrosponding tokens,
/// to be able to give runtime errors
pub fn generate<T: Word>(tokens: Vec<Token>) -> (Vec<T>, Vec<Token>) {
    let mut mem: Vec<T> = Vec::with_capacity(tokens.len());
    let mut final_tokens: Vec<Token> = Vec::with_capacity(tokens.len());
    for token in tokens {
        if final_tokens.len() > 0xFFF0 {
            log::error!("Program is too big");
            terminate!();
        }
        match &token.variant {
            TokenVariant::DecLiteral { value } => {
                let as_word =  T::from_int(*value);
                if let Some(word) = as_word {
                    mem.push(word);
                    final_tokens.push(token.clone());
                } else {
                    asm_error!(
                        &token.info,
                        "Number {} does not fit within word size",
                        value,
                    );
                }
            }

            // Ideally none of these would be here
            TokenVariant::Scope | TokenVariant::Unscope | TokenVariant::LabelDefinition { .. } => {
                continue;
            }
            _ => {
                asm_error!(&token.info, "Unprocessed token",);
            }
        }
    }
    (mem, final_tokens)
}

use crate::codegen::Word;
use crate::runtimes::RuntimeError;
use crossterm::event::KeyCode;
use std::{
    num::Wrapping,
    time::{Duration, Instant},
};

use crate::runtimes::get_key;

/// Returns the a result with either the complete program output, or a runtime error, as well as
/// the total executions executed, and the time spent on IO. Breakpoints are considered fatal
pub fn interpret<W: Word>(mem: &mut [W]) -> (Result<String, RuntimeError>, u128, Duration) {
    let mut prev_pc: usize = 0xFFFF;
    let mut pc = 0;
    let mut total_ran: u128 = 0;
    let mut io_buffer = String::new();
    let mut io_time: Duration = Duration::new(0, 0);


    loop {
        if pc + 2 >= mem.len() {
            return (Err(RuntimeError::COutOfRange(prev_pc)), total_ran, io_time);
        }
        let a = mem[pc].to_usize();
        let b = mem[pc + 1].to_usize();
        let c = mem[pc + 2].to_usize();

        let mut result: W = Word::from_int(0).unwrap();

        if a == W::IO_ADDR {
            let timer = Instant::now();

            let c = match get_key() {
                KeyCode::Char(x) => x,
                KeyCode::Delete => break,
                _ => '\0',
            };
            io_time += timer.elapsed();
            mem[b] = Word::from_int(c as u16 as i32).unwrap();


        } else if b == W::IO_ADDR {
            let ch = mem[a].to_char();
            io_buffer.push(ch);

            let timer = Instant::now();
            print!("{ch}");
            io_time += timer.elapsed();
        } else if b == W::DEBUG_ADDR {
            let ch = mem[a].to_int_string();

            io_buffer.push_str(&ch);

            let timer = Instant::now();
            println!("{ch}");
            io_time += timer.elapsed();
        } else if a >= mem.len() {
            return (Err(RuntimeError::AOutOfRange(pc)), total_ran, io_time);
        } else if  b >= mem.len() {
            return (Err(RuntimeError::BOutOfRange(pc)), total_ran, io_time);
        } else {
                result = mem[b].wrapping_sub(mem[a]);
                mem[b] = result;
        }
        total_ran += 1;

        prev_pc = pc;
        if result.leq() {
            if c == W::IO_ADDR {
                break;
            } else if c == W::DEBUG_ADDR {
                // Fatal error on breakpoint
                return (Err(RuntimeError::Breakpoint(pc)), total_ran, io_time);
            }
            pc = c;
        } else {
            pc += 3;
        }
    }
    (Ok(io_buffer), total_ran, io_time)
}

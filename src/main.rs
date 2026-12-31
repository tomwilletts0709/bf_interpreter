use std::env;
use std::fs;
use std::io;
use std::io::Read;

const MEMORY_SIZE: usize = 3000;

fn main() -> Result<(), io::Error> {
    let path = env::args().nth(1).unwrap_or("hello.bf".to_string());
    let code = fs::read(path)?;
    simpleinterp(&code);
    Ok(())
}

fn simpleinterp(code: &[u8]) {
    let mut tape = [0u8; MEMORY_SIZE];
    let mut pc: usize = 0;
    let mut dataptr: usize = 0;

    while pc < code.len() {
        match code[pc] {
            b'>' => dataptr += 1,
            b'<' => dataptr -= 1,
            b'+' => tape[dataptr] = tape[dataptr].wrapping_add(1),
            b'-' => tape[dataptr] = tape[dataptr].wrapping_sub(1),
            b'.' => print!("{}", tape[dataptr] as char),
            b',' => {
                let mut buf = [0u8; 1];
                if io::stdin().read_exact(&mut buf).is_ok() {
                    tape[dataptr] = buf[0];
                }
            }
            b'[' => {
                if tape[dataptr] == 0 {
                    let mut bracket_nesting = 1;
                    while bracket_nesting > 0 {
                        pc += 1;
                        if code[pc] == b'[' {
                            bracket_nesting += 1;
                        }
                        if code[pc] == b']' {
                            bracket_nesting -= 1;
                        }
                    }
                }
            }
            b']' => {
                if tape[dataptr] != 0 {
                    let mut bracket_nesting = 1;
                    while bracket_nesting > 0 {
                        pc -= 1;
                        if code[pc] == b']' {
                            bracket_nesting += 1;
                        }
                        if code[pc] == b'[' {
                            bracket_nesting -= 1;
                        }
                    }
                }
            }
            _ => {}
        }
        pc += 1;
    }
}

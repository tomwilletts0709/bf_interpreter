use std::fs;
use std::io;
use std::io::Read;
//std::env::args()

const MEMORY_SIZE: usize = 3000;

fn main() -> Result<(), io::Error> {
    let code = fs::read("hello.bf")?;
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
            b'.' => tape[dataptr] = print!("{}", tape[dataptr] as char)
            b',' => {
                use std::io::Read; 
                std::io::stdin().read_exact(&mut buf);
            }
            b'[' => {
                    if tape[dataptr] == 0 {

                    }
                }
         
            _ => {}
        }
        pc += 1;
    }
}

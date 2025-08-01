use std::fs;
use std::collections::HashMap;
use std::io::{self, Read};

enum Opcode {
    Right,
    Left,
    Inc,
    Dec,
    Output,
    Input,
    LeftBracket,
    RightBracket,
}

fn lex (source: &String) -> Vec<Opcode> {
    let mut opcodes: Vec<Opcode> = Vec::new();
    let characters: Vec<char> = source.chars().collect();

    for character in characters.iter() {
        opcodes.push(match *character {
            '>' => Opcode::Right,
            '<' => Opcode::Left,
            '+' => Opcode::Inc,
            '-' => Opcode::Dec,
            '.' => Opcode::Output,
            ',' => Opcode::Input,
            '[' => Opcode::LeftBracket,
            ']' => Opcode::RightBracket,
            _ => continue
        });
    }
    opcodes
}

fn execute(opcodes: &Vec<Opcode>, matches: &HashMap<usize, usize>) {
    const MEMORY_SIZE: isize = 30000;
    let mut data_pointer: isize = 0;
    let mut memory: [isize; MEMORY_SIZE as usize] = [0; MEMORY_SIZE as usize];

    let mut instruction_pointer = 0;
    while instruction_pointer < opcodes.len() {
        match opcodes[instruction_pointer] {
            Opcode::Left => {
                data_pointer = (data_pointer - 1 + MEMORY_SIZE) % MEMORY_SIZE;
                instruction_pointer += 1;
            }
            Opcode::Right => {
                data_pointer = (data_pointer + 1 + MEMORY_SIZE ) % MEMORY_SIZE;
                instruction_pointer += 1;
            }
            Opcode::Inc => {
                memory[data_pointer as usize] += 1;
                instruction_pointer += 1;
            }
            Opcode::Dec => {
                memory[data_pointer as usize] -= 1;
                instruction_pointer += 1;
            }
            Opcode::Output => {
                print!("{}", memory[data_pointer as usize] as u8 as char);
                instruction_pointer += 1;
            }
            Opcode::Input => {
                let mut buffer = [0; 1];
                let reading_result = io::stdin().read_exact(&mut buffer);
                match reading_result {
                    Ok(_) => {
                        memory[data_pointer as usize] = buffer[0] as isize;
                        instruction_pointer += 1;
                    }
                    Err(error) => {
                        println!("Failed to read the input: {:?}", error);
                    }
                }
            }
            Opcode::LeftBracket => {
                if memory[data_pointer as usize] != 0 {
                    instruction_pointer += 1;
                    continue;
                }
                instruction_pointer = matches[&instruction_pointer];
            }
            Opcode::RightBracket => {
                if memory[data_pointer as usize] == 0 {
                    instruction_pointer += 1;
                    continue;
                }
                instruction_pointer = matches[&instruction_pointer];
            }
        }
    }
}

fn matches(opcodes: &Vec<Opcode>) -> HashMap<usize, usize> {
    let mut matches: HashMap<usize, usize> = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();

    for i in 0..opcodes.len() {
        match opcodes[i] {
            Opcode::LeftBracket => { stack.push(i) }
            Opcode::RightBracket => {
                let pop_result = stack.pop();
                match pop_result {
                    Some(pop_result) => {
                        matches.insert(pop_result, i);
                        matches.insert(i, pop_result);
                    }
                    None => {
                        println!("Unmatched right bracket at opcode {i}");
                    }
                }
            }
            _ => continue
        }
    }
    matches
}

fn main() {
    let reading_result = fs::read_to_string("./input.bf");
    match reading_result {
        Ok(mut contents) => {
            contents.retain(|c| !c.is_whitespace());
            let opcodes = lex(&contents);
            let matching = matches(&opcodes);
            execute(&opcodes, &matching);
        }
        Err(error) => {
            panic!("There was a problem reading the input file: {:?}", error);
        }
    }
}
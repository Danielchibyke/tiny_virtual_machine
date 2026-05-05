// use core::slice::SliceIndex;
use std::sync::Mutex;
use std::{
    array,
    io::{self, Read, Write, stdin},
    str::FromStr,
    time::Duration,
};
mod vm_compiler;
use vm_compiler::compiler::code_compile as code_compiler;

// A simple virtual machine with 4 registers and 8 bytes of memory
//Global var section

fn init_storage() -> ([u8; 4], [u8; 8]) {
    let registers: [u8; 4] = [0; 4];
    let memory: [u8; 8] = [0; 8];
    (registers, memory)
}



//utils

//instruction set section
fn mov(reg1: &str, reg2: &str, registers: &mut [u8; 4], memory: &mut [u8; 8]) {
    //check if ins1 is a register or memory address
    //check if ins2 is a register or memory address
    //move the value from ins2 to ins1
    match reg1.chars().nth(0).unwrap() {
        'r' => {
            let reg_num = reg1.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            match reg2.chars().nth(0).unwrap() {
                'r' => {
                    let reg_num2 = reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    registers[reg_num] = registers[reg_num2];
                    registers[reg_num2] = 0;
                    // println!("r1{}", registers[reg_num]);
                }
                'm' => {
                    let mem_num = reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    registers[reg_num] = memory[mem_num];
                    memory[mem_num] = 0;
                }
                _ => println!("Invalid instruction"),
            }
        }
        'm' => {
            let mem_num = reg1.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            match reg2.chars().nth(0).unwrap() {
                'r' => {
                    let reg_num2 = reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    memory[mem_num] = registers[reg_num2];
                    registers[reg_num2] = 0;
                }
                'm' => {
                    let mem_num2 = reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    memory[mem_num] = memory[mem_num2];
                    memory[mem_num2] = 0;
                }
                _ => println!("Invalid instruction"),
            }
        }
        _ => println!("Invalid instruction"),
    }
}

fn wrt(mem_addr: &str, value: u8, registers: &mut [u8; 4], memory: &mut [u8; 8]) {
    match mem_addr.chars().nth(0).unwrap() {
        'm' => {
            let mem_num = mem_addr.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            memory[mem_num] = value;
        }

        'r' => {
            let reg_num = mem_addr.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            registers[reg_num] = value;
        }
        _ => println!("Invalid instruction"),
    }
}
fn add(sum_reg: &str, reg1: &str, reg2: &str, registers: &mut [u8; 4], memory: &mut [u8; 8]) {
    match sum_reg.chars().nth(0).unwrap() {
        'r' => {
            let sum_reg_num = sum_reg.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            match reg1.chars().nth(0).unwrap() {
                'r' => {
                    let reg1_num = reg1.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    match reg2.chars().nth(0).unwrap() {
                        'r' => {
                            let reg2_num =
                                reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                            registers[sum_reg_num] =
                                registers[reg1_num].wrapping_add(registers[reg2_num]);
                        }
                        'm' => {
                            let mem2_num =
                                reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                            registers[sum_reg_num] =
                                registers[reg1_num].wrapping_add(memory[mem2_num]);
                        }
                        _ => println!("Invalid instruction"),
                    }
                }
                'm' => {
                    let mem1_num = reg1.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    match reg2.chars().nth(0).unwrap() {
                        'r' => {
                            let reg2_num =
                                reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                            registers[sum_reg_num] =
                                memory[mem1_num].wrapping_add(registers[reg2_num]);
                        }
                        'm' => {
                            let mem2_num =
                                reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                            registers[sum_reg_num] =
                                memory[mem1_num].wrapping_add(memory[mem2_num]);
                        }
                        _ => println!("Invalid instruction"),
                    }
                }
                _ => println!("Invalid instruction"),
            }
        }
        _ => println!("Invalid instruction"),
    }
}

fn halt() {
    unsafe {
        clock = false;
    }
}
fn del(mem_addr: &str, registers: &mut [u8; 4], memory: &mut [u8; 8]) {
    match mem_addr.chars().nth(0).unwrap() {
        'm' => {
            let mem_num = mem_addr.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            memory[mem_num] = 0;
        }

        'r' => {
            let reg_num = mem_addr.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            registers[reg_num] = 0;
        }
        _ => println!("Invalid instruction"),
    }
}
//jump function jumps to specified code line number. since we are using a loop to execute the code,
//we can just change the loop index to jump to the specified line number.
// if the line number is out of bounds, we can just ignore the instruction.
fn jmp(
    line_num: usize,
    registers: &mut [u8; 4],
    memory: &mut [u8; 8],
    code_file: Vec<[&str; 4]>,
    &code: &[&str; 4],
    &inst: &[&str; 4],
) {
    if line_num < code_file.len() {
        //execute the instruction at the specified line number
    }
}
//fn for comparing values
fn cmp(reg1: &str, reg2: &str) {

}
fn prnt (reg: &str, registers: &mut [u8; 4], memory: &mut [u8; 8]) {
    match reg.chars().nth(0).unwrap() {
        'r' => {
            let reg_num = reg.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            println!("R{}: {}", reg_num, registers[reg_num]);
        }
        'm' => {
            let mem_num = reg.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            println!("M{}: {}", mem_num, memory[mem_num]);
        }
        _ => println!("Invalid instruction"),
    }
}

fn vm_run<Any>(
    code: &[&str; 4],
    movee: fn(reg1: &str, reg2: &str, registers: &mut [u8; 4], memory: &mut [u8; 8]),
    wrt: fn(mem_addr: &str, value: u8, registers: &mut [u8; 4], memory: &mut [u8; 8]),
    add: fn(sum_reg: &str, reg1: &str, reg2: &str, registers: &mut [u8; 4], memory: &mut [u8; 8]),
    del: fn(mem_addr: &str, registers: &mut [u8; 4], memory: &mut [u8; 8]),
    halt: fn(),
    jmp: fn(
        line_num: usize,
        registers: &mut [u8; 4],
        memory: &mut [u8; 8],
        code_file: Vec<[&str; 4]>,
        code: &[&str; 4],
        inst: &[&str; 4],
    ),
    prnt: fn(reg: &str, registers: &mut [u8; 4], memory: &mut [u8; 8]),

    registers: &mut [u8; 4],
    memory: &mut [u8; 8],
    code_file: Vec<[&str; 4]>,
    inst: &[&str; 4],
) -> [usize; 2] {
    let mut mov_ins = movee;
    let mut add_ins = add;
    let mut halt_ins = halt;
    let mut wrt_ins = wrt;
    let mut del_ins = del;
    let mut jmp_ins = jmp;
    let mut prnt_ins = prnt;

    let mut i: usize = 1;
    let mut ins_state: usize = 0;

    //loop through the code and execute instructions
    for ins in code {
        if matches!(ins, &"mov" | &"add" | &"wrt" | &"halt" | &"del" | &"jmp"|&"prnt") {
            if &"mov" == ins {
                mov_ins = movee;
                println!("mov");
                mov_ins(
                    &code[1].to_lowercase() as &str,
                    &code[2].to_lowercase() as &str,
                    registers,
                    memory,
                );
            } else if ins == &"add" {
                println!("add");
                add_ins = add;
                add_ins(
                    &code[1].to_lowercase() as &str,
                    &code[2].to_lowercase() as &str,
                    &code[3].to_lowercase() as &str,
                    registers,
                    memory,
                );
            } else if ins == &"halt" {
                println!("halt");
                halt_ins = halt;
                halt_ins();
            } else if ins == &"wrt" {
                wrt_ins = wrt;
                println!("write:");
                wrt_ins(
                    &code[1].to_lowercase() as &str,
                    code[2].parse::<u8>().unwrap(),
                    registers,
                    memory,
                );
            } else if ins == &"del" {
                println!("del");
                del_ins = del;
                del_ins(&code[1].to_lowercase() as &str, registers, memory);
            } else if ins == &"jmp" {
                println!("jmp");
                ins_state += 1;

                i = code[1].parse::<usize>().unwrap();
                println!("jumping to line: {}{:?}", i, code_file[i]);
            } else if ins == &"prnt" {
                println!("print");
                prnt_ins = prnt;
                prnt_ins(&code[1].to_lowercase() as &str, registers, memory);
            } else {
                println!("invalid vm_run instruction: {:?}", code);
            }
        }
    }
    // println!("Registers: {:?}", registers);
    // println!("Memory: {:?}", memory);
    // println!("-----------------------------");
    return [i, ins_state];
}

//main function
static mut clock: bool = true;
fn main() {
    //initialize registers and memory
    let (mut registers, mut memory) = init_storage();
    loop {
        let mut i: usize = 0;
        //test code to execute by the vm
             let code = "
           wrt R1 17
            mov R0 R1
            add R2 R0 R1
            wrt M0 5
            mov R3 M0
            add R2 R2 R3
            jm 4
            halt";

        // user input code to execute by the vm
        let mut input: String = String::new();
        println!("Press ctl + z to run code.");
        io::stdin().read_to_string(&mut input).unwrap();

        let mut code_file: Vec<[&str; 4]> = code_compiler(&input);

        let mut inst = &code_file[i];

      
        while unsafe { clock } {
            if inst[0] == "jmp" {
                i = 0;
                i = inst[1].parse().unwrap()
            }
            // println!("jmp i:{}", i);
            inst = &code_file[i];
            i += vm_run::<[usize; 1]>(
                &inst as &[&str; 4],
                mov,
                wrt,
                add,
                del,
                halt,
                jmp,
                prnt,
                &mut registers,
                &mut memory,
                code_file.clone(),
                &mut inst,
            )[0];

            println!("{}", i);
        }
        println!("Registers: {:?}", registers);
println!("Memory: {:?}", memory);
println!("-----------------------------");
        unsafe { clock = true };
    }
}

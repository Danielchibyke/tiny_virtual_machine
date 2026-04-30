// use core::slice::SliceIndex;
// use std::{ array, io};

// A simple virtual machine with 4 registers and 8 bytes of memory
//Global var section
// static mut instuction_set: [u8; 16] = [0;16];


//struct and methods section



fn init_storage() -> ([u8; 4], [u8; 8]){
    let registers: [u8; 4] = [0;4];
    let memory: [u8; 8]=[0;8];
    (registers, memory)
}

//utils



//instruction set section
fn mov(reg1: &str, reg2: &str,registers: &mut [u8; 4],memory: &mut [u8; 8]){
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
                    // println!("r1{}", registers[reg_num]);
                },
                'm' => {
                    let mem_num = reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    registers[reg_num] = memory[mem_num];
                },
                _ => println!("Invalid instruction"),
            }
        },
        'm' => {
            let mem_num = reg1.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            match reg2.chars().nth(0).unwrap() {
                'r' => {
                    let reg_num2 = reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    memory[mem_num] = registers[reg_num2];
                },
                'm' => {
                    let mem_num2 = reg2.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
                    memory[mem_num] = memory[mem_num2];
                },
                _ => println!("Invalid instruction"),
            }
        },
        _ => println!("Invalid instruction"),
    }   
    
}

fn wrt(mem_addr: &str, value: u8, registers: &mut [u8; 4],memory: &mut [u8; 8]){
      match mem_addr.chars().nth(0).unwrap() {
        'm' => {
            let mem_num = mem_addr.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            memory[mem_num] = value;
        },
       

        'r' => {
            let reg_num = mem_addr.chars().nth(1).unwrap().to_digit(10).unwrap() as usize;
            registers[reg_num] = value;
        },
        _=> println!("Invalid instruction"),
    }

}
static R0: &str = "r0";
static R1: &str = "r1";
static R2: &str = "r2";
static R3: &str = "r3";
static M0: &str = "m0";

    fn main(){

 let (mut registers,mut memory) = init_storage();
   

wrt(R0, 8, &mut registers, &mut memory);   

mov(R2, R0, &mut registers, &mut memory);

 let r = registers;
 let m = memory;
 println!("reg: {:?} mem: {:?} test: {}", r, m, registers[0]);
    
}
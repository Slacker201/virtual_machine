#![allow(dead_code)]
use crate::vm::{memory::Memory, op_code::OpCode};





pub struct Executer {
    fn_stack: Vec<u32>,
    registers: [u32; 256],
    memory: Memory,
}


impl Executer {
    pub fn new() -> Executer {
        Executer { fn_stack: Vec::new(), registers: [0; 256], memory: Memory::new() }
    }
    pub fn execute(&mut self, bytecode: Vec<OpCode>) {
        let mut pc = 0;
        let mut normal_pc_move;
        loop {
            normal_pc_move = true;
            if pc >= bytecode.len() {
                break;
            }

            match &bytecode[pc] {
                OpCode::LoadC32(register, constant) => {
                    self.registers[*register as usize] = *constant;
                },
                OpCode::LoadC8(register, constant) => {
                    self.registers[*register as usize] = *constant as u32;
                }
                OpCode::Load32(register, mem_addr) => {
                    self.registers[*register as usize] = self.memory.get_u32(*mem_addr);
                },
                OpCode::Load8(register, mem_addr) => {
                    self.registers[*register as usize] = self.memory.get(*mem_addr) as u32;
                }
                OpCode::Store32(register, mem_addr) => {
                    self.memory.set_u32(*mem_addr, self.registers[*register as usize]);
                },
                OpCode::Store8(register, mem_addr) => {
                    self.memory.set(*mem_addr, self.registers[*register as usize] as u8);
                }
                OpCode::SystemOut(register) => {
                    println!("{}", self.registers[*register as usize]);
                },
                OpCode::Add(target_register, operand_1_register, operand_2_register) => {
                    self.registers[*target_register as usize] = self.registers[*operand_1_register as usize] + self.registers[*operand_2_register as usize];
                },
                OpCode::Sub(target_register, operand_1_register, operand_2_register) => {
                    self.registers[*target_register as usize] = self.registers[*operand_1_register as usize] - self.registers[*operand_2_register as usize];
                },
                OpCode::CopyR(r1, r2) => {
                    self.registers[*r1 as usize] = self.registers[*r2 as usize];
                },
                OpCode::SwapR(r1, r2) => {
                    let v_r1 = self.registers[*r1 as usize];
                    self.registers[*r1 as usize] = self.registers[*r2 as usize];
                    self.registers[*r2 as usize] = v_r1;
                }
                OpCode::CopyM(mem_addr1, mem_addr2) => {
                    self.memory.set(*mem_addr2, self.memory.get(*mem_addr1));
                }
                OpCode::SwapM(mem_addr1, mem_addr2) => {
                    let v_m1 = self.memory.get(*mem_addr1);
                    self.memory.set(*mem_addr1, self.memory.get(*mem_addr2));
                    self.memory.set(*mem_addr2, v_m1);
                }
            }

            if normal_pc_move {
                pc += 1;
            }
        }
    }
}
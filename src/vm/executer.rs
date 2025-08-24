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
                    self.set_reg(register, *constant);
                },
                OpCode::LoadC8(register, constant) => {
                    self.set_reg(register, *constant as u32);
                },
                OpCode::Load32(register, mem_addr) => {
                    self.set_reg(register, self.memory.get_u32(*mem_addr));
                },
                OpCode::Load8(register, mem_addr) => {
                    self.set_reg(register, self.memory.get(*mem_addr) as u32);
                }
                OpCode::Store32(register, mem_addr) => {
                    self.memory.set_u32(*mem_addr, self.reg(register));
                },
                OpCode::Store8(register, mem_addr) => {
                    self.memory.set(*mem_addr, self.reg(register) as u8);
                }
                OpCode::SystemOut(register) => {
                    println!("{}", self.reg(register));
                },
                OpCode::Add(target_register, operand_1_register, operand_2_register) => {
                    self.set_reg(
                        target_register,
                        self.reg(operand_1_register) + self.reg(operand_2_register),
                    );
                },
                OpCode::Sub(target_register, operand_1_register, operand_2_register) => {
                    self.set_reg(
                        target_register,
                        self.reg(operand_1_register) - self.reg(operand_2_register),
                    );
                },
                OpCode::Div(target_register, operand_1_register, operand_2_register) => {
                    let divisor = self.reg(operand_2_register);
                    if divisor == 0 {
                        self.set_reg(target_register, 0);
                        break;
                    }
                    self.set_reg(
                        target_register,
                        self.reg(operand_1_register) / divisor,
                    );
                },
                OpCode::Mul(target_register, operand_1_register, operand_2_register) => {
                    self.set_reg(target_register, self.reg(operand_1_register) * self.reg(operand_2_register));
                }
                OpCode::CopyR(r1, r2) => {
                    self.set_reg(r1, self.reg(r2));
                },
                OpCode::SwapR(r1, r2) => {
                    let v_r1 = self.reg(r1);
                    self.set_reg(r1, self.reg(r2));
                    self.set_reg(r2, v_r1);
                },
                OpCode::CopyM(mem_addr1, mem_addr2) => {
                    self.memory.set(*mem_addr2, self.memory.get(*mem_addr1));
                },
                OpCode::SwapM(mem_addr1, mem_addr2) => {
                    let v_m1 = self.memory.get(*mem_addr1);
                    self.memory.set(*mem_addr1, self.memory.get(*mem_addr2));
                    self.memory.set(*mem_addr2, v_m1);
                },
                OpCode::Gt(r1, r2, r3) => {
                    self.set_reg(r1, (self.reg(r2) > self.reg(r3)) as u32);
                },
                OpCode::Lt(r1, r2, r3) => {
                    self.set_reg(r1, (self.reg(r2) < self.reg(r3)) as u32);
                },
                OpCode::Eq(r1, r2, r3) => {
                    self.set_reg(r1, (self.reg(r2) == self.reg(r3)) as u32);
                },
                OpCode::UJMP(instruction_address) => {
                    pc = *instruction_address as usize;
                    normal_pc_move = false;
                },
                OpCode::CJMP(register, instruction_address) => {
                    if self.reg(register) != 0 {
                        pc = *instruction_address as usize;
                        normal_pc_move = false;
                    }
                }
                OpCode::NOP => {}
            }

            if normal_pc_move {
                pc += 1;
            }
        }
    }



    fn reg(&self, reg_addr: &u8) -> u32 {
        self.registers[*reg_addr as usize]
    }

    fn set_reg(&mut self, reg_addr: &u8, val: u32) {
        self.registers[*reg_addr as usize] = val;
    }
}
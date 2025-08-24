#![allow(dead_code)]
type RegisterAddress = u8;
type ConstantU8 = u8;
type ConstantU32 = u32;
type MemoryAddress = u32;
type InstructionAddress = u32;

pub enum SystemRegister {
    SystemOut, SystemIn
}


pub enum OpCode {
    LoadC8(RegisterAddress, ConstantU8),
    LoadC32(RegisterAddress, ConstantU32),
    Load8(RegisterAddress, MemoryAddress),
    Load32(RegisterAddress, MemoryAddress),
    Store8(RegisterAddress, MemoryAddress),
    Store32(RegisterAddress, MemoryAddress),
    SystemOut(RegisterAddress),
    CopyR(RegisterAddress, RegisterAddress),
    SwapR(RegisterAddress, RegisterAddress),
    CopyM(MemoryAddress, MemoryAddress),
    SwapM(MemoryAddress, MemoryAddress),
    Add(RegisterAddress, RegisterAddress, RegisterAddress),
    Sub(RegisterAddress, RegisterAddress, RegisterAddress),
    Div(RegisterAddress, RegisterAddress, RegisterAddress),
    Mul(RegisterAddress, RegisterAddress, RegisterAddress),
    Gt(RegisterAddress, RegisterAddress, RegisterAddress),
    Lt(RegisterAddress, RegisterAddress, RegisterAddress),
    Eq(RegisterAddress, RegisterAddress, RegisterAddress),
    UJMP(InstructionAddress),
    CJMP(RegisterAddress, InstructionAddress),
    NOP,
}
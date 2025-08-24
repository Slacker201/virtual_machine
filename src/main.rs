use crate::vm::op_code::OpCode;




mod vm;
mod arg_parser;
fn main() {
    let mut vm = vm::executer::Executer::new();

    let program = vec![
        OpCode::LoadC32(1, 1),
        OpCode::LoadC32(2, 1),
        OpCode::LoadC32(4, 420),
        OpCode::Add(1, 1, 2),
        OpCode::Eq(5, 1, 4),
        OpCode::CJMP(5, 7),
        OpCode::UJMP(3),
        OpCode::SystemOut(1),
    ];
    vm.execute(program);
}

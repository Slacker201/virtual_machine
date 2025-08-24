use crate::vm::op_code::OpCode;




mod vm;
mod arg_parser;
fn main() {
    let mut vm = vm::executer::Executer::new();

    let program = vec![
        OpCode::LoadC32(1, 5),
        OpCode::LoadC32(2, 5),
        OpCode::Add(0, 1, 2),
        OpCode::SystemOut(0)
    ];
    vm.execute(program);
}

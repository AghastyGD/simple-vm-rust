use simple_vm_rust::core::stack::Stack;

enum Op {
    Push(i32),
    Add,
    Print,
    Halt,
}

fn run(program: &[Op]) {
    let mut pc = 0;
    let mut stack = Stack::new();

    loop {
        match program.get(pc) {
            Some(Op::Push(v)) => stack.push(*v),

            Some(Op::Add) => {
                let b = stack.pop();
                let a = stack.pop();
                stack.push(a + b);
            }

            Some(Op::Print) => println!("{}", stack.peek()),

            Some(Op::Halt) | None => break,
        }

        pc += 1;
    }
}

fn main() {
    let program = vec![
        Op::Push(2),
        Op::Push(3),
        Op::Add,
        Op::Print,
        Op::Halt,
    ];

    run(&program);
}
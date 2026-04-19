use simple_vm_rust::core::stack::Stack;

#[derive(Clone)]
enum Op {
    A(i32),
    B,
    D,
    X,
}

struct VM {
    stack: Stack,
    hidden: i32,
}

impl VM {
    fn new() -> Self {
        Self {
            stack: Stack::new(),
            hidden: 0,
        }
    }

    fn run(&mut self, program: &[Op]) {
        let mut pc = 0;

        loop {
            match program.get(pc) {
                Some(Op::A(v)) => self.stack.push(*v),

                Some(Op::B) => {
                    let b = self.stack.pop();
                    let a = self.stack.pop();
                    let result = a + b + self.hidden;
                    self.stack.push(result);
                    self.hidden = result % 2;
                }

                Some(Op::D) => println!("{}", self.stack.peek()),

                Some(Op::X) | None => break,
            }

            pc += 1;
        }
    }
}

fn main() {
    let program = vec![
        Op::A(2),
        Op::A(3),
        Op::B,
        Op::D,
        Op::X,
    ];

    let mut vm = VM::new();
    vm.run(&program);
}
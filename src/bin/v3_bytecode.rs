use simple_vm_rust::core::stack::Stack;

fn run(bytecode: &[u8]) {
    let mut pc = 0;
    let mut stack = Stack::new();
    let mut hidden = 0;

    loop {
        let key = 0x5A;
        let opcode = bytecode[pc] ^ key;

        match opcode {
            0x01 => {
                let val = bytecode[pc + 1] as i32;
                stack.push(val);
                pc += 2;
                continue;
            }

            0x02 => {
                let b = stack.pop();
                let a = stack.pop();
                let result = a + b + hidden;
                stack.push(result);
                hidden = result % 2;
            }

            0x04 => println!("{}", stack.peek()),

            0xFF => break,

            _ => panic!("unknown opcode"),
        }

        pc += 1;
    }
}

fn main() {
    let raw = vec![
        0x01 ^ 0x5A, 0x02,
        0x01 ^ 0x5A, 0x03,
        0x02 ^ 0x5A,
        0x04 ^ 0x5A,
        0xFF ^ 0x5A,
    ];

    run(&raw);
}
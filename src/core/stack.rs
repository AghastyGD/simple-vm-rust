pub struct Stack {
    data: Vec<i32>,
}

impl Stack {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn push(&mut self, val: i32) {
        self.data.push(val);
    }

    pub fn pop(&mut self) -> i32 {
        self.data.pop().expect("stack underflow")
    }

    pub fn peek(&self) -> i32 {
        *self.data.last().expect("empty stack")
    }

}
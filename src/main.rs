mod test;

fn main() {
    let mut stack: Stack<i32> = Stack::new();

    println!("Tom stack til start {}", stack.is_empty());
    println!("peek på tom stack{:?}", stack.peek());
    println!("pop på tom stack{:?}", stack.pop());

    stack.push(1);
    stack.push(2);
    stack.push(3);
    println!("stack er tom? {}", stack.is_empty());
    stack.print();

    println!("peek: {:?}", stack.peek());

    println!("pop: {:?}", stack.pop());
    println!("pop: {:?}", stack.pop());
    println!("pop: {:?}", stack.pop());
    println!("pop: {:?}", stack.pop());

    println!("stack er tom? {}", stack.is_empty());

    let mut a: Stack<String> = Stack::new();
    a.push(String::from("Hello"));
    a.push(String::from("World"));
    a.print();
}

pub struct Stack<T> {
    data: Vec<T>,
}

// implementere Stack
impl<T> Stack<T> {
    // bruges til at oprette nye Stacks
    pub fn new() -> Self {
        Stack { data: Vec::new() }
    }

    // bruges til at indsætte ny data, skal ændre, derfor mut
    pub fn push(&mut self, value: T) {
        self.data.push(value);
    }

    // bruges til at fjerne toppen
    // mut fordi man ændrer
    // option fordi den kan være tom, returnerer T fordi vi får ejerskab
    pub fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    // bruges til at se toppen uden at fjerne
    // ikke mut fordi vi kun læser
    // option fordi den kan være tom, returnerer reference saa vi ikke flytter værdien
    pub fn peek(&self) -> Option<&T> {
        self.data.last()
    }

    // bruges til at printe ud, ikke mut fordi vi bare refererer
    // læse uden at ændre
    pub fn print(&self)
    where
        T: std::fmt::Debug,
    {
        println!("{:?}", self.data);
    }

    // tjekker om stacken er tom
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

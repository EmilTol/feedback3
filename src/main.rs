mod test;

fn main() {
    println!("Hello, world!");
    println!("Hello hello ello llo lo o ..");

    let mut s: Stack<i32> = Stack::new();

    s.push(10);
    s.push(20);
    s.pop();
    s.push(3);

    println!("{:?}", s.print());

    let mut a: Stack<String> = Stack::new();
    a.push(String::from("Hello"));
    a.push(String::from("World"));
    println!("{:?}", a.print());

}

pub struct Stack<T> {
    data: Vec<T>,
}
//implementere Stack
impl<T> Stack<T> {
    //bruges til at oprette nye Stacks
   pub fn new() -> Self {
        Stack { data: Vec::new() }
    }

    //bruges til at indsætte ny data, skal ændre, derfor mut
   pub fn push(&mut self, value: T) {
        self.data.push(value);
    }

    //bruges til at fjerne toppen
    //mut fordi man ændre
    //option fordi de kan være tomt, returnere T fordi vi får ejerskab
   pub fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    //bruges til at print ud, ikke mut fordi vi bare refere
    //læse uden at ændre
   pub fn print(&self)
        where
            T: std::fmt::Debug,
    {
        println!("{:?}", self.data);
    }


   pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}


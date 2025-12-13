struct Order{
    price: u32,
    quantity: u32
}

impl Order{
    fn is_available(&self) -> bool{
        return self.quantity>0;
    }
}

fn main() {
    let order = Order { price: 10, quantity: 0 };
    let available = order.is_available(); // <- llamas al método
    println!("{}", available); // imprime true o false
}

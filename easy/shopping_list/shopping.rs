use std :: io;

#[derive(Debug)]
struct Shopping_Cart{
    item : String,
    price : f32,
}

fn main(){

    let mut _storage: Vec<Shopping_Cart> = vec![];

loop{
    let mut _user = String :: new();
    println!("1. Add item");
    println!("2. View cart");
    println!("3. Checkout\n");
    io::stdin().read_line(&mut _user).unwrap();
    let _user : u8 = _user.trim().parse().unwrap();

    match _user{
        1 =>    {let mut _item = String :: new();
                println!("\nwhat item would you like to add");
                io::stdin().read_line(&mut _item).unwrap();
                let _item = _item.trim();

                let mut _price = String :: new();
                println!("\nwhat is the price of the item");
                io::stdin().read_line(&mut _price).unwrap();
                let _price : f32 = _price.trim().parse().unwrap();

                _storage.push(Shopping_Cart{item: _item.to_string(), price: _price});
                println!("\n");
                }       
        2 => {for x in &_storage{
                println!("{} : {}", x.item, x.price);
                }
                println!("\n");
            }
        3 => {break}
        _ => println!("Invalid, please chose number 1 - 3"),
    
        }
    }
    
    let mut _sum_price : f32 = 0.0;
    for x in &_storage{
        _sum_price += x.price;
    }
    println!("Your total is ${_sum_price}\n");

    let mut _discount = String :: new(); 
    println!("Do you have a discount code? y/n");
    io::stdin().read_line(&mut _discount).unwrap();
    let _discount = _discount.trim();

    if _discount == "y"{
        let mut _code = String :: new(); 
        println!("whats the code:");
        io::stdin().read_line(&mut _code).unwrap();
        let _code = _code.trim();
        
        if _code == "SAVE10" || _code == "SAVE20"{
            if _code == "SAVE10"{
                _sum_price -= _sum_price * 0.10;
                println!("Discounted total: ${_sum_price}");
            }
            else if _code == "SAVE20"{
                _sum_price -= _sum_price * 0.20;
                println!("Discounted total: ${_sum_price}");
            }
        }
    }
}
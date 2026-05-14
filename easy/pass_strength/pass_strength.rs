use std::io;

fn check_user_length(password : &str) -> bool{
    if password.len() <= 5{
        false
    }
    else{
        true
    }   

}

fn check_user_lowercase(password : &str) -> bool{
    for c in password.chars(){
        if c.is_lowercase(){
            return true
        }
    }
    false
}

fn check_user_uppercase(password : &str) -> bool{
    for c in password.chars(){
        if c.is_uppercase(){
            return true
        }
    }
    false
}

fn check_user_numbers(password : &str) -> bool{
    for c in password.chars(){
        if c.is_numeric(){
            return true
        }
    }
    false
}

fn check_user_specialchar(password : &str) -> bool{
    for c in password.chars(){
        if "!@#$%^&*".contains(c){
            return true
        }
    }
    false
}



    
fn main(){

    let mut user = String :: new();
    io::stdin().read_line(&mut user).unwrap();
    let user = user.trim();

    if check_user_length(user) && check_user_lowercase(user) && check_user_uppercase(user) && check_user_numbers(user) && check_user_specialchar(user){
        println!("Password is good");
    }
    else{
        println!("Password is not good, you need: ");
        if !check_user_length(user){
            println!("more chars");
        }
        if !check_user_lowercase(user){
            println!("at least one lowercase char");
        }
        if !check_user_numbers(user){
            println!("at least one number");
        }
        if !check_user_uppercase(user){
            println!("at least one uppercase char");
        }
        if !check_user_specialchar(user){
            println!("at least one special char");
        }
    }
}
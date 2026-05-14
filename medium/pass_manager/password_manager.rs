use std::io;
use std::collections::HashMap;
use std::fs;
use std::io::Write;

struct UserInfo{
    website : String,
    username : String,
    password : String,
}

fn add_pass(data: &mut HashMap<String, UserInfo>, master_key : &str){
    let mut _web = String :: new();
    println!("Add a website:");
    io::stdin().read_line(&mut _web).unwrap();
    let _web = _web.trim();

    let mut _user = String :: new();
    println!("Add a username:");
    io::stdin().read_line(&mut _user).unwrap();
    let _user = _user.trim();

    let mut _pass = String :: new();
    println!("Add a password:");
    io::stdin().read_line(&mut _pass).unwrap();
    let _pass = _pass.trim();

    let _pass = encryption(_pass, master_key);

    let _user1 = UserInfo{
        website : _web.to_string(),
        username : _user.to_string(),
        password : _pass.to_string(),
    };
    data.insert(_user1.website.clone(), _user1);
}

fn get_user_pass(data: &HashMap<String, UserInfo>, master_key : &str){
    let mut _web = String :: new();
    println!("Whats the website?");
    io::stdin().read_line(&mut _web).unwrap();
    let _web = _web.trim();
    
    match data.get(_web){
        Some(x) => println!("Your username and password are {} : {}", x.username, decryption(&x.password, master_key)),
        None => println!("Your info doesnt exist"),
    };
}

fn list_sites(data: & HashMap<String, UserInfo>){
    for (k,v) in data{
        println!("{k}");
    }
}

fn rm_pass(data: &mut HashMap<String, UserInfo>, website : String){
    data.remove(&website);
}

//vigenere encryption :), simple but works
fn encryption(pass : &str, key : &str) -> String{
    let mut result = String::new();
    let key = key.to_uppercase();
    let mut i = 0;
    
    for c in pass.chars(){
        if c.is_alphabetic(){
            let key_char = key.as_bytes()[i % key.len()] as u8;
            let shift = key_char - b'A';
            
            let encrypted = if c.is_uppercase(){
                (c as u8 - b'A' + shift) % 26 + b'A'
            } 
            else{
                (c as u8 - b'a' + shift) % 26 + b'a'
            };
            
            result.push(encrypted as char);
            i += 1;
        } 
        else{
            result.push(c);
        }
    }
    result
}

fn decryption(pass : &str, key : &str) -> String{
    let mut result = String::new();
    let key = key.to_uppercase();
    let mut i = 0;
    
    for c in pass.chars(){
        if c.is_alphabetic(){
            let key_char = key.as_bytes()[i % key.len()] as u8;
            let shift = key_char - b'A';
            
            let encrypted = if c.is_uppercase(){
                (c as u8 - b'A' + 26 - shift) % 26 + b'A'
            } 
            else{
                (c as u8 - b'a' + 26 - shift) % 26 + b'a'
            };
            
            result.push(encrypted as char);
            i += 1;
        } 
        else{
            result.push(c);
        }
    }
    result
}

fn save(data : &HashMap<String, UserInfo>){
    let mut result = String :: new();
    for (k, v) in data{
        let x = format!("{}, {}, {}\n", k, v.username, v.password);
        result.push_str(&x);
    }
    fs::write("passwords.txt", result);
}

fn load_info(data :&mut HashMap<String, UserInfo>){
    match fs::read_to_string("passwords.txt"){
        Ok(x) => {
            for line in x.lines(){
                let p : Vec<&str>= line.split(',').collect();
                let entry = UserInfo{
                    website: p[0].trim().to_string(),
                    username: p[1].trim().to_string(),
                    password: p[2].trim().to_string(),
                };
            data.insert(entry.website.clone(), entry);
            }
        }
        Err(_) => println!("File doesnt exist or is empty"),
    }
}

fn main(){
    let mut _data: HashMap<String, UserInfo> = HashMap :: new();
    load_info(&mut _data);

    let mut _master_key = String :: new();
    println!("What is the Master Key or set a Master Key?");
    io::stdin().read_line(&mut _master_key).unwrap();
    let _master_key = _master_key.trim();

    loop{
        let mut _user = String :: new();
        println!("1. Add password");
        println!("2. Get username and password");
        println!("3. List all sites");
        println!("4. Delete entry");
        println!("5. Exit");
        io::stdin().read_line(&mut _user).unwrap();
        let _user : u8 = _user.trim().parse().unwrap();

        match _user{
            1 => add_pass(&mut _data, &_master_key),
            2 => get_user_pass(&_data, &_master_key),
            3 => list_sites(&_data),
            4 => {
                let mut _web = String :: new();
                println!("What website of the entry");
                io::stdin().read_line(&mut _web).unwrap();
                let _web = _web.trim();

                rm_pass(&mut _data, _web.to_string());
            }
            5 => { save(&_data);
                break;}
            _ => println!("Invalid choice, choose number from 1-5"),
        }
    }
}
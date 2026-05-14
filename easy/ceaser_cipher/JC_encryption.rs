use std::io;

fn encryption(message: &str, shift: u8) -> String{
    let mut _result = String :: new();
    for _c in message.chars(){
        if _c.is_alphabetic(){
            if _c.is_uppercase(){
                let _shifted = ((_c as u8 - b'A') + shift) %26 + b'A';
                _result.push(_shifted as char);
            }
            else{
                let _shifted =((_c as u8 - b'a') + shift) %26 + b'a';
                _result.push(_shifted as char);
            }
        }
        else{
            _result.push(_c);
        }
    }
    _result
}

fn decryption(message: &str, shift: u8) -> String{
    let mut _result = String :: new();
    for _c in message.chars(){
        if _c.is_alphabetic(){
            if _c.is_uppercase(){
                let _shifted = ((_c as u8 - b'A') + 26 - shift) % 26 + b'A';
                _result.push(_shifted as char);
            }
            else{
                let _shifted = ((_c as u8 - b'a') + 26 - shift) % 26 + b'a';
                _result.push(_shifted as char);
            }
        }
        else{
        _result.push(_c); 
        }
    }
    _result
}

fn main(){

    let mut _enc_or_dec = String :: new();
    println!("Would you like to encrypt or decrypt?");
    io::stdin().read_line(&mut _enc_or_dec).unwrap();
    let _enc_or_dec = _enc_or_dec.trim();

    if _enc_or_dec == "encrypt"{
        let mut _message = String :: new();
        println!("What message would you like to encrypt?");
        io::stdin().read_line(&mut _message).unwrap();
        let _message = _message.trim();

        let mut _shfit = String :: new();
        println!("What shift would you like the encryption to be?");
        io::stdin().read_line(&mut _shfit).unwrap();
        let _shfit = _shfit.trim().parse().unwrap();
        println!("Your encrypted message is: {}", encryption(_message, _shfit));
    }
    else{
        let mut _encryption = String :: new();
        println!("What the encryption you want to decrypt?");
        io::stdin().read_line(&mut _encryption).unwrap();
        let _encryption = _encryption.trim();
        
        let mut _shfit = String :: new();
        println!("Whats the shift of the encryption?");
        io::stdin().read_line(&mut _shfit).unwrap();
        let _shfit = _shfit.trim().parse().unwrap();

        println!("Your decrypted message is {}", decryption(_encryption, _shfit));

    }




}
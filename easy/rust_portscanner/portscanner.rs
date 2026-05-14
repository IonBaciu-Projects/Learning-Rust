use std::io;
use std::net::TcpStream;
use std::time::Duration;

fn anyone_home(_ip : &str, _port : u16) -> bool{
    let _addr = format!("{}:{}", _ip, _port);
    let _time = Duration::from_millis(200);
    match TcpStream::connect_timeout(&_addr.parse().unwrap(), _time){
        Ok(_) => true,
        Err(_) => false,
    }
}

fn main(){

    let mut _ip_addr = String :: new();
    println!("What is the IP addr:");
    io::stdin().read_line(&mut _ip_addr).unwrap();
    let _ip_addr = _ip_addr.trim();

    let mut _port_start = String :: new();
    println!("What is starting port?");
    io::stdin().read_line(&mut _port_start).unwrap();
    let mut _port_start = _port_start.trim().parse().unwrap();

    let mut _port_end = String :: new();
    println!("What is ending port?");
    io::stdin().read_line(&mut _port_end).unwrap();
    let _port_end = _port_end.trim().parse().unwrap();


    while _port_start <= _port_end{
        if anyone_home(_ip_addr, _port_start){
            println!("Port {} is open", _port_start);
        }
        _port_start += 1;
        }
}
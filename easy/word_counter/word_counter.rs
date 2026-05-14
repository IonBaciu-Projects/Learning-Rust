use std::io;
use std::collections::HashMap;

fn word_counter(sentence : &str) -> u16{
    let mut counter = 0;
    let sentence = sentence.trim();
    for _x in sentence.split_whitespace(){
        counter += 1
    }
    counter
}

fn char_counter(sentence : &str) -> u16{
    let mut counter = 0;
    let sentence = sentence.trim();
    let sentence = sentence.replace(' ', "");
    for _x in sentence.chars(){
        counter += 1
    }
    counter
}

fn vowel_counter(sentence : &str) -> u16{
    let sentence = sentence.trim();
    let mut counter = 0;
    for x in sentence.chars(){
        if "aeiouAEIOU".contains(x){
            counter += 1
        }
    }
    counter
}

fn most_repeated(sentence : &str) -> String{
    let mut _reps = HashMap :: new();
    let sentence = sentence.trim();

    for x in sentence.split_whitespace(){
            *_reps.entry(x).or_insert(0) += 1;
        }
    let mut _highest = 0;
    let mut _rep_word = "";
    for (key, value) in _reps{
        if value > _highest{
            _highest = value;
            _rep_word = key;

        }
    }
    _rep_word.to_string()
}


fn main(){

    let mut _user = String :: new();
    println!("Type a sentence");
    io::stdin().read_line(&mut _user).unwrap();
    let _user = _user.trim();

    println!("Your sentence has {} words", word_counter(_user));
    println!("Your sentence has {} chars", char_counter(_user));
    println!("Your sentence has {} vowels", vowel_counter(_user));
    println!("Your sentences most repeated word is {}", most_repeated(_user));
}
#![allow(warnings)]

use std::io;

#[derive(Debug)]
struct Students{
    student: String,
    grade: u8,
}

fn _get_letter(grade : u8) -> &'static str{
    if grade >= 90 && grade <= 100{
        return "A";
    }
    else if grade < 90 && grade >= 80{
        return "B"
    }
    else if grade < 80 && grade >= 70{
        return "C"
    }
    else if grade < 70 && grade >= 60{
        return "D"
    }
    else{
        return "F"
    }
}


fn main(){

    let mut _s_storage = vec![];

    loop{
        let mut student_name = String::new();
        println!("What is the students name:");
        io::stdin().read_line(&mut student_name).unwrap();
        let student_name = student_name.trim();

        let mut student_grade = String::new();
        println!("What is the students grade:");
        io::stdin().read_line(&mut student_grade).unwrap();
        let student_grade: u8 = student_grade.trim().parse().unwrap();

        let _student_1 = Students{
            student : student_name.to_string(),
            grade : student_grade,
        };
        _s_storage.push(_student_1);

        let mut _cont = String::new();
        println!("add another? y/n:");
        io::stdin().read_line(&mut _cont).unwrap();
        let _cont = _cont.trim();
        
        if _cont == "n"{
            break
        }
    }

    for s in &_s_storage{
        println!("{} got a {} - {}", s.student, s.grade, _get_letter(s.grade));
    }

    let mut _grade_total = 0;
    let mut _highest_grade = &_s_storage[0];
    let mut _lowest_grade = &_s_storage[0];
    for g in &_s_storage{
        _grade_total += g.grade;
        if g.grade > _highest_grade.grade{
            _highest_grade = g;
        }
        if g.grade < _lowest_grade.grade{
            _lowest_grade = g;
        }
    

    }
    let _avg_grade = _grade_total / _s_storage.len() as u8;
    println!("The student avg was {_avg_grade}");
    println!("The student with the highest grade is {} with a grade of {} - {}", _highest_grade.student, _highest_grade.grade, _get_letter(_highest_grade.grade));
    println!("The student with the lowest grade is {} with a grade of {} - {} ", _lowest_grade.student, _lowest_grade.grade, _get_letter(_lowest_grade.grade));

    

}



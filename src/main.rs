use rand::prelude::*;
use std::io;
use std::time::Instant;

const OPERATORS: [&str; 3] = [
    "+", "-", "*"
    ];

const MIN_OPERAND: i32 = 3;
const MAX_OPERAND: i32 = 12;
const TOTAL_PROBLEMS: i32 = 3;

fn main() {
    let mut wrong = 0;
    println!("Press \"Enter\" to start");
    let mut to_start= String::new();
    io::stdin().read_line(&mut to_start).unwrap();

    let start = Instant::now();

    for i in 0..TOTAL_PROBLEMS{
        let mut guess = String::new();
        let problem = generate_problem();
        
        loop{
            guess.clear();
            println!("Problem #{}:\n{}", i+1, problem.expression);
            io::stdin().read_line(&mut guess).expect("invalid input");
            let guess: i32 = guess.trim().parse().unwrap();

            if guess == problem.answer{
                break;
            }

            wrong += 1;
            println!("Wrong, try again.");
        }
        

    }
    let duration = start.elapsed();
    println!("You win!!!");

    if wrong == 1 {
        println!("You had 1 wrong answer");
    } else {
        println!("You had {wrong} wrong answers");
    }
    println!{"it took you {:.2?}secs", duration};
    
}

fn generate_problem() -> Problem{
    let mut rng = rand::rng();
    
    let left = rng.random_range(MIN_OPERAND..=MAX_OPERAND);
    let right = rng.random_range(MIN_OPERAND..=MAX_OPERAND);
    let operator = OPERATORS.choose(&mut rng).unwrap();
    let answer = match *operator {
        "+" => left + right,
        "-" => left - right,
        "*" => left * right,
        _ => unreachable!(),

    };

    Problem{
        expression: format!("{} {} {}", left, operator, right),
        answer,
    }
    
}

struct Problem {
    expression: String,
    answer: i32,
}
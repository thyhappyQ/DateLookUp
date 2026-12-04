use colored::Colorize;

/// See the 1st arg user entered as a date
fn main(){
    let target_date = std::env::args().nth(1);
    if target_date.is_none() {
        println!("{}","Please provide a date as an argument.".bright_red());
        return;
    }
    let target_date = target_date.unwrap();

    println!("Target date: {}", target_date.bright_white());

    
}
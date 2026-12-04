use colored::Colorize;
use chrono::Datelike;

/// See the 1st arg user entered as a date
fn main(){
    // Get user input from command line arguments
    let target_date = std::env::args().nth(1);
    if target_date.is_none() {
        println!("{}","Please provide a date as an argument.".bright_red());
        return;
    }
    let target_date = target_date.unwrap();

    println!("Target date: {}", target_date.bright_blue());

    // Get the date for both today and target
    let today = chrono::Local::now().date_naive();
    let mut target = chrono::NaiveDate::parse_from_str(&target_date, "%Y-%m-%d");

    if target.is_err(){
        target = chrono::NaiveDate::parse_from_str(&target_date, "%Y.%m.%d");
    }

    if target.is_err(){
        target = chrono::NaiveDate::parse_from_str(&target_date, "%Y/%m/%d");
    }

    if target.is_err(){
        const LEGAL_FORMATS: [&str; 3] = ["YYYY-MM-DD", "YYYY.MM.DD", "YYYY/MM/DD"];
        println!("{}{}",
        "Invalid date format. Please use one of the following formats:\n".bright_red(),
        LEGAL_FORMATS.join("\n").bright_yellow());
        return;
    }
    let target = target.unwrap();

    println!("Today(Local time): {}", today.to_string().bright_blue());

    // Get the difference in days between today and target
    let difference = target.signed_duration_since(today).num_days();
    println!("Difference in days: {}", difference.to_string().bright_blue());

    // Get the day of week for the target date
    let week = target.weekday();
    let week_str = {
        match week {
            chrono::Weekday::Mon => "Monday",
            chrono::Weekday::Tue => "Tuesday",
            chrono::Weekday::Wed => "Wednesday",
            chrono::Weekday::Thu => "Thursday",
            chrono::Weekday::Fri => "Friday",
            chrono::Weekday::Sat => "Saturday",
            chrono::Weekday::Sun => "Sunday",
        }
    };
    println!("Target date is: {}", week_str.to_string().bright_blue());
}
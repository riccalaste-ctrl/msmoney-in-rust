//! Sonda delle traduzioni usata da `tools/prove_translated_functions.py`.
//!
//! Stampa un solo intero, senza JSON né log, così l'oracolo originale e la
//! replica Rust possono essere confrontati byte per byte dal generatore di
//! prove.

use microsoft_money_rust::translated::api;

fn arg(args: &[String], index: usize) -> i32 {
    args.get(index)
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0)
}

fn argf(args: &[String], index: usize) -> f64 {
    args.get(index)
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(0.0)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let function = args.get(1).map(String::as_str).unwrap_or("");
    let output = match function {
        "calculate_roi" => {
            format!("{:016x}", api::calculate_roi(argf(&args, 2), argf(&args, 3)).to_bits())
        }
        "make_four_digit_year" => api::make_four_digit_year(arg(&args, 2)).to_string(),
        "between" => api::between(arg(&args, 2), arg(&args, 3), arg(&args, 4)).to_string(),
        "is_space" => (api::is_space(arg(&args, 2) as i8) as i32).to_string(),
        "is_alpha" => (api::is_alpha(arg(&args, 2) as i8) as i32).to_string(),
        "upper_ascii" => (api::upper_ascii(arg(&args, 2) as i8) as i32).to_string(),
        "is_valid_currency_id" => (api::is_valid_currency_id(arg(&args, 2)) as i32).to_string(),
        "is_digit" => (api::is_digit(arg(&args, 2) as i8) as i32).to_string(),
        "is_leap_year" => (api::is_leap_year(arg(&args, 2)) as i32).to_string(),
        "days_in_month_original" => {
            api::days_in_month_original(arg(&args, 2), arg(&args, 3)).to_string()
        }
        "valid_date_params" => {
            (api::valid_date_params(arg(&args, 2), arg(&args, 3), arg(&args, 4)) as i32)
                .to_string()
        }
        "is_valid_date_char" => {
            (api::is_valid_date_char(arg(&args, 2) as i8) as i32).to_string()
        }
        other => {
            eprintln!("funzione sconosciuta: {other}");
            std::process::exit(2);
        }
    };
    println!("{output}");
}

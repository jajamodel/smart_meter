use std::io;

fn main() {
    println!("🔌 EKEDC Smart Meter Billing System 🔋");
    println!("Enter your electricity usage in kWh:");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let usage: f64 = input.trim().parse().expect("Please enter a valid number");

    let rate: f64;

    if usage > 200.0 {
        rate = 30.0;
    } else if usage > 100.0 {
        rate = 25.0;
    } else {
        rate = 20.0;
    }

    let total_bill = usage * rate;

    println!("-------------------------------");
    println!("Electricity Usage: {:.1} kWh", usage);
    println!("Rate per Unit: ₦{:.0}", rate);
    println!("Total Bill: ₦{:.2}", total_bill);
    println!("-------------------------------");
}


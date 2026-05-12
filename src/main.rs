use std::collections::HashMap;
use std::io;

#[derive(Debug)]
struct Bill {
    name: String,
    amount: f64,
}

fn get_input() -> String {
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).expect("Failed to read line");
    buffer.trim().to_string()
}

fn add_bill(bills: &mut HashMap<String, Bill>) {
    println!("Enter Bill Name (or 'back'):");
    let name = get_input();
    if name == "back" { return; } // Stage 3: Go back logic
    
    println!("Enter Amount (numbers only, no commas):");
    let amount: f64 = get_input().parse().unwrap_or(0.0);
    
    let bill = Bill { name: name.clone(), amount };
    bills.insert(name, bill);
    println!("Bill added!");
}

fn view_bills(bills: &HashMap<String, Bill>) {
    println!("\n--- Current Bills ---");
    if bills.is_empty() {
        println!("No bills found.");
    }
    for bill in bills.values() {
        println!("Item: {} | Owed: ${:.2}", bill.name, bill.amount);
    }
}

fn remove_bill(bills: &mut HashMap<String, Bill>) {
    println!("Enter name to remove (or 'back'):");
    let name = get_input();
    if name == "back" { return; }

    if bills.remove(&name).is_some() {
        println!("Removed!");
    } else {
        println!("Bill not found.");
    }
}

// STAGE 3 FUNCTION: Edit
fn edit_bill(bills: &mut HashMap<String, Bill>) {
    println!("Enter the name of the bill to edit (or 'back'):");
    let name = get_input();
    if name == "back" { return; }

    // Check if the bill actually exists
    if let Some(bill) = bills.get_mut(&name) {
        println!("Enter new amount for {}:", name);
        let amount_input = get_input();
        if amount_input == "back" { return; }
        
        let new_amount: f64 = amount_input.parse().unwrap_or(bill.amount);
        bill.amount = new_amount;
        println!("Updated!");
    } else {
        println!("Bill not found.");
    }
}

fn main() {
    let mut bills: HashMap<String, Bill> = HashMap::new();

    loop {
        println!("\n--- Bill Manager ---");
        println!("1. Add Bill");
        println!("2. View Bills");
        println!("3. Remove Bill");
        println!("4. Edit Bill"); // New for Stage 3
        println!("5. Exit");
        print!("Choose: ");

        match get_input().as_str() {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "5" => break,
            _ => println!("Invalid choice"),
        }
    }
}

//Using a hash map and vectors, create a text interface to allow a user to add employee names to a department in a company; for example, “Add Sally to Engineering” or “Add Amir to Sales.” Then let the user retrieve a list of all people in a department or all people in the company by department, sorted alphabetically.

use std::collections::HashMap;
use std::io::stdin;

fn main() {
    let mut employee_name: Vec<String> = Vec::new();
    //let mut department = HashMap::new();
    
    println!("Welcome to the Department Dashboard");
    loop { 
        println!("\nSelect the operation to perform");
        println!("1. Add Employee");
        println!("2. Logout\n");

        let mut user_option = String::new();
        stdin().read_line(&mut user_option)
            .expect("Failed to read user input");

        let user_option: u32 = match user_option.trim().parse() {
            Ok(num) => num,
            Err(_) => 0
         };

        if user_option != 0 && user_option<3 {
            if user_option == 1 {
                println!("\nWelcome to the adding employee page");

                println!("\nEnter employee department (Engineering): ");
                let mut department = String::new();
                stdin().read_line(&mut department).expect("Failed to read the department!!");

                println!("Enter Employee name: ");
                let mut name = String::new();
                stdin().read_line(&mut name).expect("Failed to read the name");
            
                let mut user = HashMap::new();
                user.insert(name, department);

                for (key, value) in user {
                    println!("Name: {key:?}, Department: {value:?}");
                }
                println!("Enter the action to perform (Add Sally Engineering): ");
                let mut add = String::new();

                stdin()
                    .read_line(&mut add)
                    .expect("Failed to read employee name");
                employee_name.push(add);

                println!("\nThe last actions performed in the system...");
                println!("{employee_name:?}");
            } else if user_option == 2 {
                println!("Exiting the dashboard BYE BYE...!");
                break;
            }
        }
    }
}

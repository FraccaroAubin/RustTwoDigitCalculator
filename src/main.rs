use std::io;

fn lire_nombre(message: &str) -> i32{
    loop {
        println!("{message}");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input = match input.trim().parse() {
            Ok(num) => break num,
            Err(_) => continue,
        };
    }
}

fn calculer_resultat(a: &i32, b: &i32, operator: &str) -> i32 {
    match operator.trim() {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" => a / b,
        _ => {
            println!("Invalid operation");
            0
        }
        }
    }

fn main() {

    loop{
        println!("Welcome to two digit calculator");

        let first_digit= lire_nombre("Type the first number : ");

        let second_digit= lire_nombre("Type the second number : ");

        println!("Saisissez l'opérateur souhaité (+,-,*,/)");

        let mut choix = String::new();
        io::stdin()
            .read_line(&mut choix)
            .expect("Failed to read line");

        if choix.trim() == "q" || choix.trim() == "quit" {
            break;
        }

        let resultat = calculer_resultat(&first_digit, &second_digit, &choix);

        println!("Le résultat est {}", resultat);
    }

}

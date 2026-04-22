use rand::Rng;
use rand::thread_rng;
use std::io;
fn main() {
    println!(
        "Welcome to Jacked, the classic game of blackjack but with a twist!
        \nIn this  version, face cards don't give you values to your pot, but instead have new effects!
        \nJack: Doubles current pot
        \nQueen: Subtracts 5 from current pot
        \nKing: Resets pot
        \nThis game is built to be played in solitaire fashion, so competing against the dealer becomes much less challenging than trying to stay within 21 points.
        \nThe dealer will pick a number between 17 (the minimum number they are allowed to stand on), and 22, which allows for them to have a bust hand.\n
        "
    );

    let dealer_total = dealer_pick();
    println!("Dealer picked: {}", dealer_total);
    if dealer_total > 21 {
        println!("Dealer busts! You win!");
        return;
    }

    println!("Your turn! Do you want to [draw] or [stand]?");
    let mut pot = 0; // Initialize pot
    loop {
        match prompt_for_operation() {
            OperationChoice::Draw => {
                let card = draw_card(&mut pot);
                println!("Your card is: {}", card);
                println!("Your current pot is: {}", pot);
                if pot > 21 {
                    println!("Busted! Better luck next time!");
                    return;
                }
            }
            OperationChoice::Stand => {
                break;
            }
        }
    }

    // After standing, compare pot to dealer_total
    if pot > dealer_total {
        println!("You win with {} vs {}!", pot, dealer_total);
    } else if pot == dealer_total {
        println!("It's a tie! {} vs {}", pot, dealer_total);
    } else {
        println!("You lose with {} vs {}!", pot, dealer_total);
    }
}
fn prompt_for_operation() -> OperationChoice {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        match OperationChoice::try_from(input.as_str()) {
            Ok(value) => return value,
            Err(_) => println!("\nError reading inquiry, please try again \n"),
        }
    }
}
enum OperationChoice {
    Draw,
    Stand,
}
impl TryFrom<&str> for OperationChoice {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.trim() {
            "draw" => Ok(OperationChoice::Draw),
            "stand" => Ok(OperationChoice::Stand),
            _ => Err(()),
        }
    }
}

fn dealer_pick() -> u32 {
    let mut rng = thread_rng();
    rng.gen_range(17..=22)
}

fn draw_card(pot: &mut u32) -> String {
    let mut card_pick = thread_rng();
    let value = card_pick.gen_range(2..14);
    match value {
        11 => {
            *pot *= 2;
            "Jack! Pot is doubled.".to_string()
        }
        12 => {
            *pot = pot.saturating_sub(5);
            "Queen! 5 points are subtracted from the pot.".to_string()
        }
        13 => {
            *pot = 0;
            "King! Your pot is reset to 0.".to_string()
        }
        _ => {
            *pot += value;
            format!("{}!", value)
        }
    }
}

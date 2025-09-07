use std::io;
use rand::Rng;

struct Responses {
    win_and_lose: (String, String),
    damage: (String, String),
}
//enum Players {
//    Player1(Player1),
//    Player2(Player2),
// }

// struct Player1 {
//     health: i8,
//     damage: u8,
// }

// struct Player2 {
//     health: i8,
//     damage: u8,
// }

enum GameState {
    Player1Wins,
    Player2Wins,
    Tie,
    InProgress,
}

enum CoinToss {
    Win,
    Lose,
}

fn coin_toss(guess:u8, secretnumber:u8) -> CoinToss {
    if guess == secretnumber {
            CoinToss::Win
    } else {
            CoinToss::Lose
    }
}    

fn player_priority(guess:u8, secretnumber:u8) -> u8{ 
    match coin_toss(guess, secretnumber) {
        CoinToss::Win => {
            let player_priority = 1;
            println!("You guessed right!\n");
            return player_priority;
        },
        CoinToss::Lose=> {
            let player_priority = 2;
            println!("Bwomp :( You guessed wrong.\n");
            return player_priority;
        }
    }
}

fn coin_flip() -> u8 {
    let mut guess = String::new();
    let secretnumber = rand::rng().random_range(..2);

    println!("Guess either 1 or 2.");
        
    io::stdin().read_line(&mut guess).expect("There was an error collecting your input for the coin flip.");
    
    let guess:u8 = guess.trim().parse().expect("There was an error converting your guess from a string to u8.");
    
    player_priority(guess, secretnumber)
}
    
fn game_status(player1_health: i8, player2_health: i8) -> GameState {
    if player2_health <= 0 && player1_health <= 0 {
        GameState::Tie
    } else if player2_health <= 0 && player1_health > 0 {
        GameState::Player1Wins
    } else if player2_health > 0 && player1_health <= 0 {
        GameState::Player2Wins
    } else {
        GameState::InProgress
    }
}
//fn player_assignment(player_priority:u8) -> Players {
//    let damage:u8 = 0;
//
//    if player_priority == 1 {
//        Players::Player1(Player1 {
//            health: 100,
//            damage,
//        })
//    } else {
//        Players::Player2(Player2 {
//        health: 100,
//        damage,
//        })
//    } 
//}

fn attack() {
    let mut player1_health = 100;
    let mut player2_health = 100;
    
    let player_priority = coin_flip();

    let response = match player_priority {
        1 => Responses {
            //if player2 wins, player one must lose.
            win_and_lose: (String::from("You lost."), String::from("You won!")),
            damage: (String::from("You dealt:"), String::from("They dealt:")),
        },
        2 => Responses {
            //if player2 wins, player1 must win.
            win_and_lose: (String::from("You won!"), String::from("You lost.")),
            damage: (String::from("They dealt"), String::from("You dealt:")),
        },
        _ => panic!("Invalid player_priority: {player_priority}"),
    };

    loop {
        // Firstly, I'll set enemy damage, then player damage. 
        // I'll have each damage subtract from eachother's health. 
        let player1_damage = rand::rng().random_range(0..=40);

        player2_health -= player1_damage;

        match game_status(player1_health, player2_health) {
            GameState::Tie => {
                println!("{} {player1_damage} damage!\n", &response.damage.0);
                
                println!("It was a tie!");
                break;
            },
            GameState::Player2Wins => {
                println!("{} {player1_damage} damage!\n", &response.damage.0);

                println!("{}", &response.win_and_lose.0);
                break;
            },
            GameState::Player1Wins => {
                println!("{} {player1_damage} damage!\n", &response.damage.0);

                println!("{}", &response.win_and_lose.1);
                break;
            },
            GameState::InProgress => {
                println!("{} {player1_damage} damage!\n", &response.damage.0);
            }
        }
        

        let player2_damage = rand::rng().random_range(0..=40);

        player1_health -= player2_damage;
       
        match game_status(player1_health, player2_health) {
            GameState::Tie => {
                println!("{} {player2_damage} damage!\n", &response.damage.1);
                
                println!("It was a tie!");
                break;
            },
            GameState::Player2Wins => {
                println!("{} {player2_damage} damage!\n", &response.damage.1);
                
                println!("{}", &response.win_and_lose.0);
                
                break;
            },
            GameState::Player1Wins => {
                println!("{} {player2_damage} damage!\n", &response.damage.1);
                
                println!("{}", &response.win_and_lose.1);
                break;
            },
            GameState::InProgress => {
                println!("{} {player2_damage} damage!\n", &response.damage.1);
            }
        }
    }   
}

fn main() {
   attack(); 
}

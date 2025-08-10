use rand::seq::SliceRandom;
use rand::thread_rng;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Card {
    rank: u8, // 1-13
    suit: &'static str,
}

impl Card {
    fn new(rank: u8, suit: &'static str) -> Self {
        Self { rank, suit }
    }

    fn display(&self) -> String {
        let rank_str = match self.rank {
            1 => "A".to_string(),
            11 => "J".to_string(),
            12 => "Q".to_string(),
            13 => "K".to_string(),
            _ => self.rank.to_string(),
        };
        format!("{} of {}", rank_str, self.suit)
    }
}

fn create_deck() -> Vec<Card> {
    let suits = ["Hearts", "Diamonds", "Clubs", "Spades"];
    let mut cards = Vec::new();
    for &suit in &suits {
        for rank in 1..=13 {
            cards.push(Card::new(rank, suit));
        }
    }
    cards
}

fn main() {
    let mut deck = create_deck();
    deck.shuffle(&mut thread_rng());

    // Split deck into two
    let mut player1 = deck[..26].to_vec();
    let mut player2 = deck[26..].to_vec();

    let mut round = 1;

    while !player1.is_empty() && !player2.is_empty() {
        println!("\n--- Round {} ---", round);

        let card1 = player1.remove(0);
        let card2 = player2.remove(0);

        println!("Player 1 plays: {}", card1.display());
        println!("Player 2 plays: {}", card2.display());

        if card1.rank > card2.rank {
            println!("Player 1 wins the round!");
            player1.push(card1);
            player1.push(card2);
        } else if card2.rank > card1.rank {
            println!("Player 2 wins the round!");
            player2.push(card1);
            player2.push(card2);
        } else {
            println!("It's a tie! (War not implemented yet)");
            // Optionally: implement war mode here
        }

        println!("Player 1 has {} cards, Player 2 has {}", player1.len(), player2.len());

        round += 1;
    }

    println!("\nGame Over!");
    if player1.is_empty() {
        println!("Player 2 wins!");
    } else {
        println!("Player 1 wins!");
    }
}

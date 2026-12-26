//! Dựng loot filter từ một bản tổng hợp Currency Exchange đã tải, để xem và đối chiếu ngoài app.
//! cargo run -p runeglass-trade --example loot -- <digest.json> <giờ Unix> <league> <relaxed|normal|strict>

use runeglass_parser::Game;
use runeglass_trade::{exchange, loot};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [file, hour, league, level] = a.as_slice() else {
        panic!("thiếu tham số, xem đầu file");
    };
    let json = std::fs::read_to_string(file).unwrap();
    let table = exchange::table(Game::Poe2, league, hour.parse().unwrap(), &json).unwrap();
    let level = serde_json::from_value(level.as_str().into()).unwrap();
    let data = loot::LootData::load(None);
    print!("{}", loot::build(&data, table.as_ref(), None, [level; 4]));
}

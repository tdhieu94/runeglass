//! Hai phím tắt người chơi tự bấm trong game: về hideout và mở wiki.
//!
//! Về hideout gửi đúng một lệnh chat `/hideout`; GGG tính một lệnh chat là một hành động. Mở
//! wiki copy món đồ dưới con trỏ một lần (như kiểm giá) rồi mở trang wiki trong trình duyệt.

use runeglass_parser::{parse_item, Game, ParsedItem, Rarity};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub fn go_hideout(release: Option<u16>) {
    std::thread::spawn(move || {
        if let Err(e) = runeglass_gamewin::send_chat_command("/hideout", release) {
            log::warn!("về hideout lỗi: {e}");
        }
    });
}

/// Trang wiki cộng đồng của món đồ: unique theo tên riêng, còn lại theo base.
fn wiki_url(item: &ParsedItem) -> String {
    let host = match item.game {
        Game::Poe1 => "www.poewiki.net",
        Game::Poe2 => "www.poe2wiki.net",
    };
    let title = if item.rarity == Rarity::Unique && !item.name.is_empty() {
        &item.name
    } else {
        &item.base_type
    };
    format!(
        "https://{host}/wiki/{}",
        runeglass_trade::encode(&title.trim().replace(' ', "_"))
    )
}

pub fn open_wiki(app: AppHandle, release: Option<u16>) {
    std::thread::spawn(move || {
        let r = runeglass_gamewin::copy_item_text(false, release, Duration::from_millis(300))
            .map_err(|e| e.to_string())
            .and_then(|(win, text)| parse_item(&text, win.game).map_err(|e| e.to_string()))
            .and_then(|item| {
                tauri_plugin_opener::open_url(wiki_url(&item), None::<&str>)
                    .map_err(|e| e.to_string())
            });
        if let Err(e) = r {
            log::warn!("mở wiki lỗi: {e}");
            let _ = app.emit_to("main", "price-check-error", e);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wiki_pages() {
        let url = |text: &str, game| wiki_url(&parse_item(text, game).unwrap());
        assert_eq!(
            url(
                "Item Class: Rings\nRarity: Unique\nKalandra's Touch\nRing\n",
                Game::Poe2
            ),
            "https://www.poe2wiki.net/wiki/Kalandra%27s_Touch"
        );
        assert_eq!(
            url(
                "Item Class: Rings\nRarity: Rare\nDoom Loop\nIron Ring\n",
                Game::Poe1
            ),
            "https://www.poewiki.net/wiki/Iron_Ring"
        );
    }
}

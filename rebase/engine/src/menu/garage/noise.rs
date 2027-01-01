//! Which sound belongs to a step through the garage pages. Read from the buttons of TakeARide
//! (type 9 commands in Install/menusmaster.sp) and from the purchase question in garagesystem.lua.
use super::{GaragePage, Page};
use dsf::sound::{BACK, MOVE, SELECT, SHUFFLE};

/// None: not a garage page, the rest of the menu decides
pub fn change(was: Page, now: Page) -> Option<u32> {
    match (was, now) {
        (Page::Garage(GaragePage::Cars(_)), _) if was == now => Some(SHUFFLE),
        (Page::Garage(_), _) if was == now => Some(MOVE),
        // the question answers with the same sound for yes, no and not enough money
        (Page::Garage(GaragePage::Order(_)), _) => Some(SELECT),
        (Page::Garage(_), _) => Some(BACK),
        _ => None,
    }
}
/// The page closes. escaped: with the key for back and not by a button
pub fn close(page: Page, escaped: bool) -> Option<u32> {
    match page {
        Page::Garage(GaragePage::Buy) => Some(SELECT),
        Page::Garage(_) => Some(if escaped { BACK } else { SELECT }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use GaragePage::*;
    #[test]
    fn garage_sounds_of_pages() {
        let g = Page::Garage;
        assert_eq!(change(g(Cars(2)), g(Cars(2))), Some(SHUFFLE));
        assert_eq!(change(g(Makes), g(Makes)), Some(MOVE));
        assert_eq!(change(g(Makes), g(Inside)), Some(BACK));
        assert_eq!(change(g(Order(3)), g(Cars(2))), Some(SELECT));
        assert_eq!(change(Page::Main, Page::Main), None);
        assert_eq!((close(g(Buy), true), close(g(Inside), true), close(g(Inside), false)), (Some(SELECT), Some(BACK), Some(SELECT)));
        assert_eq!(close(Page::Main, true), None);
    }
}

use rune::{Cx, El, col, el, row};

use crate::State;
use crate::ui::{LINE, color, player, rooms_sidebar};

pub(crate) fn view(s: &State, _: &mut Cx<State>) -> El {
    col().w_full().h_full().fill(color("#121512"))
        .child(row().w_full().grow(1.0).min_h(0.0)
            .child(rooms_sidebar(s))
            .child(el().w(1.0).h_full().fill(color(LINE))))
        .child(el().w_full().h(1.0).fill(color(LINE)))
        .child(player(s))
}

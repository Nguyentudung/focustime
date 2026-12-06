use crate::state::State;
use rune::{Cx, El};

use super::pages::dashboard;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    dashboard::view(s, cx)
}

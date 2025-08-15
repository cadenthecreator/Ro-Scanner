mod roapi;

use std::collections::HashMap;
use iced::widget::button;
use iced::{Application, Element};
use crate::roapi::{Group, User};

#[derive(Debug, Clone, Copy)]
enum Message {
    NONE
}

#[derive(Default)]
struct Scanner {
    users: HashMap<u64, User>,
    groups: HashMap<u64, Group>
}

impl Scanner {
    pub fn view(&self) -> Element<'_, Message> {
        button("test").on_press(Message::NONE).into()
    }

    pub fn update(&mut self, message: Message) {

    }
}

fn main() -> iced::Result {
    iced::run("Ro Scanner", Scanner::update, Scanner::view)
}

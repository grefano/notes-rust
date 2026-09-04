
use iced::widget::{Column, button, text, column};

#[derive(Debug, Clone, Copy)]
enum Message {
    Increment,
    Decrement,
}
#[derive(Default)]
struct Counter {
    value: i64,
}
impl Counter {

    fn view(&self) -> Column<Message> {
        // The buttons
        let increment = button("+").on_press(Message::Increment);
        let decrement = button("-").on_press(Message::Decrement);

        // The number
        let counter = text(self.value);

        // The layout
        column![increment, counter, decrement]

    }
    fn update(&mut self, message: Message, ) {
        match message {
            Message::Increment => {
                self.value += 1;
            }
            Message::Decrement => {
                self.value -= 1;
            }
        }
    }
}



pub fn gui_loop() {
    loop{

        iced::run("title",Counter::update, Counter::view);
    }
}

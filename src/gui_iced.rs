
use iced::{Fill, Font, Theme, widget::{Column, Text, button, column, container, text}};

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
    fn update(&mut self, message: Message) {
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


#[derive(Default)]
struct Note {
    text: String,
}
impl Note {
    fn view(&self) -> Column<Message> {
        column![]

    }
    fn update(&mut self, message: Message) {
        
    }

}


#[derive(Default)]
struct IcedGui {}
impl IcedGui {
    fn view(&self) -> Column<Message> {

        let mut col = column!();
        // The layout
        for _ in 0..10 {
            col = col.push(
                text("aetlaetjae").font(Font::MONOSPACE)
                .size(30).line_height(1.5).width(Fill).height(Fill).center()

            );
            


        }

        col

    }
    fn update(&mut self, message: Message) {
    }
}


pub fn gui_loop() {
    loop {
        let _ = iced::run(IcedGui::update, IcedGui::view);

        //iced::run("title",Counter::update, Counter::view);
        //iced::run("title",Note::update, Note::view);


    }
}

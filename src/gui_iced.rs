
use iced::{Color, Element, Fill, Font, Length, Renderer, Size, Theme,
    advanced::{layout, renderer},
    widget::{Column, Rule, Text, button, column,
    container::{self, layout}, text}
};
use crate::model::{NOTES};
use iced::advanced::Widget;


#[derive(Debug, Clone, Copy)]
enum Message {
    //Quit,
}



#[derive(Default)]
struct Caret { }
impl Caret {
    fn view(&self) -> Element<'_, Message> {
        text("Hello").into()
        
    }
    fn update(&mut self, message: Message) {
    }

}
impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Caret where Renderer: renderer::Renderer {

    fn size(&self) -> iced::Size<iced::Length> {
        Size::new(Length::Fixed(2.0), Length::Fixed(2.0))
        
    }
    fn layout(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &Renderer,
        limits: &iced::advanced::layout::Limits,
    ) -> iced::advanced::layout::Node
    {
        layout::atomic(limits, Length::Fixed(2.0), Length::Fixed(2.0))
        
    }
    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle,
    )
    {
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                ..Default::default()
            }
            
            , Color::BLACK, );

        
    }

}

#[derive(Default)]
struct IcedGui {}
impl IcedGui {
    fn view(&self) -> Column<Message> {

        let mut col = column!();
        // The layout
        for note in NOTES.lock().unwrap().iter() {
            col = col.push(
                text(note.text.clone()).font(Font::DEFAULT)
                .size(24).line_height(1.0).width(Fill).height(Fill).center()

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

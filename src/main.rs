

// qual datastructure usar pra guardar as notas sem reallocar o vetor o tempo inteiro?
// lista encadeada: o encadeamento representaria oq? se for a relação text-after, e quanto as notas fora 

use iced::widget::shader::wgpu::hal::auxil::db;
use iced::widget::{Column, button, text, column};

mod ui;
use crate::ui::*;
mod model;
use crate::model::*;


use std::{cell::RefCell};




pub fn print_note<'a>(note: &Note, notes: &Vec<Note>, relations_infos: &'a Vec<RelationInfo>){
    println!("NOTE: {}", note.text);
    for r in relations_infos.iter() {
    
        for n in r.registry.borrow().iter(){
            let note_first = &notes[n.note_first];
            let note_second = &notes[n.note_second];
            if std::ptr::eq(note_second, note){
                println!("<- {}", String::from_iter(note_first.text.chars().skip(0).take(10)));
                continue;
            }
            if std::ptr::eq(note_first, note){
                println!("-> {}", String::from_iter(note_second.text.chars().skip(0).take(10)));
                continue;
            }
            
        }

    } 
}

pub fn create_sample_notes_and_relations<'a>(){

    let mut notes = NOTES.lock().unwrap();
    let mut relations_infos = RELATIONS_INFOS.lock().unwrap();
    // creating sample notes
    notes.push(Note { text: "note legal 1".to_owned() });
    notes.push(Note { text: "aefpoaejfoij 2".to_owned() });
    notes.push(Note { text: "vzlm legau 3".to_owned() });
   

    relations_infos.push(RelationInfo { name: "teste".to_owned(), registry: RefCell::new(Vec::new())});
    relations_infos[0].registry.borrow_mut().push(Relation { note_first: 0, note_second: 1 });
    relations_infos[0].registry.borrow_mut().push(Relation { note_first: 1, note_second: 2 });
}

pub fn print_notes_by_relation(note: NoteRef, notes: &Vec<Note>, relation_info: &RelationInfo) {
    let mut first = note;
    for r in relation_info.registry.borrow().iter() {
        if r.note_first != first {
            continue;
        }

        let note_second = &notes[r.note_second];
        println!("- {}", note_second.text);
        first = r.note_second;

    }
}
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
fn get_flags_all(args: Vec<String>) -> (Vec<String>, Vec<String>){
    let mut flags = Vec::new();
    let mut otherargs = Vec::new();

    for arg in args {
        if let None = arg.find("--") {
            flags.push(arg);
        } else {
            otherargs.push(arg);
        }
    }
    
    (flags, otherargs)
}
fn cli_visitor(args: Vec<String>){
    for a in args {
        if a == "--gui" {
            
        } else {
            cli_visitor(args);
        }
    }



}
fn extract_argument(args: Vec<String>, arg: String, predicate: fn(String) -> bool) -> Option<Vec<String>>{
    let mut inner_args: Option<Vec<String>> = None;
    for a in args {
        if let Some(ref mut y) = inner_args {
            if predicate(a.clone()) {
                y.push(a);
            }
        } else {
            if a == arg {
                inner_args = Some(Vec::new());
            }
        }
        
    }
    inner_args
}


fn cli(args: Vec<String>) {
    let args_raw = input_note_creation_args(args);
    cli_create_note(args_raw);

    let mut ctx_ui = CtxUI { selected_note: 0 };
    loop {
        ui_prompt();
        let in_options = input_option();
        let option = UIOption::try_from(in_options);

        dbg!(&option);


        if let Ok(o) = option {
            dbg!(&o);
            if run_input_option(o, &mut ctx_ui) == false {
                println!("quit");
                return;
            }
        } else {
            println!("invalid option");
        }

    }
}

fn gui() {

        
        let counter = Counter { value: 0};

        loop{

            iced::run("title",Counter::update, Counter::view);
        }
}

fn cli_arg_flag_gui(arg: String) {
    if (arg == "--gui"){

    }

}

/*
como criar um cli-visitor q passa a responsabilidade de parsear comandos pra um parser especifico
- como fazer o visitor pai (ret) continuar iterando ignorando os argumentos do visitor filho
    - 1/ guardar index com a iteração dos visitor incrementando ele, então no final do visitor filho o index vai ter pulado
        ! mas aí a função input_note_creation_args ia precisar usar a interface do cli-visitor, oq nao faz sentido
mockup:
main_clivis -> command line output vistiro



? compilador de CLI faz sentido? existe algo no algoritmo de parsing q poderia ser otimizado em runtime mas não em compiletime (qnd os programadores ainda não decidiram como vai ser a estrutura de comandos) ? não é pra presumir q o user digitou certo
*/


pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    create_sample_notes_and_relations();


    let flag_gui = extract_argument(args.clone(), "--gui".to_owned(), |arg| false);
    dbg!(flag_gui);

    cli_visitor(args);

    let args_gui = ;
    let args_cli = ;
    if  {
        gui();
    } else {
        cli(args_cli);

    }



}


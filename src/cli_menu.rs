use std::io::stdin;

use crate::{cli_note_creation::{input_note_creation_scan, validate_note_creation_args}, model::NOTES, ui::CtxUI};


pub fn ui_prompt() {
    println!("1: create note");
    println!("2: up note");
    println!("3: down note");
    println!("4: show notes");
    println!("0: quit");
}
pub fn input_option() -> usize {

    let mut in_option = String::new();
    stdin().read_line(&mut in_option).expect("failed to read line");
    in_option = in_option.strip_suffix("\n").unwrap().to_owned();
    println!("option {}", in_option);

    match in_option.parse::<usize>() {
        Ok(o) => o,
        Err(err) => {
            println!("{}", err);
            0
        },
        
    }


    
    

}
#[derive(Debug)]
pub enum UIOption {
    Quit,
    CreateNote,
    RelationUp,
    RelationDown,
    ShowNotes,
}

impl TryFrom<usize> for UIOption {
    type Error = &'static str;
    fn try_from(value: usize) -> Result<Self, Self::Error> {
        println!("value {}", value);
        match value {
            0 => Ok(UIOption::Quit),
            1 => Ok(UIOption::CreateNote),
            2 => Ok(UIOption::RelationUp),
            3 => Ok(UIOption::RelationDown),
            4 => Ok(UIOption::ShowNotes),
            _ => Err("invalid option"),

        } 
    }
}


pub fn run_cli_input_option(option: UIOption, ui: &mut CtxUI) -> bool {
    println!("run input");
    match option {
        UIOption::CreateNote => {
            let args_raw = input_note_creation_scan();
            let args = validate_note_creation_args(args_raw);
            match args {
                Ok(a) => ui.create_note(a),
                Err(e) => println!("argumento inválido: {}", e),
            }
        },
        UIOption::RelationUp => {
            ui.relation_step(-1);
        },
        UIOption::RelationDown => {
            ui.relation_step(1);
        },
        UIOption::ShowNotes => {
            let notes = NOTES.lock().unwrap();
            for n in notes.iter() {
                println!("- {}", n.text)

            }
        },
        UIOption::Quit => {
            return false
        }

    }
    true
}

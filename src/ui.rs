
use std::io;

use crate::{model::*, print_note};

pub struct CtxUI {
    pub selected_note: NoteRef,
}

impl CtxUI {
    pub fn show_notes(&self) {
        let notes = NOTES.lock().unwrap();
        for n in notes.iter() {
            println!("- {}", n.text)

        }
    }
    pub fn create_note(&mut self) {

        let args_raw = input_note_creation_scan();
        if let Some(n) = cli_create_note(args_raw){
            self.selected_note = n;
        }
    }
    pub fn relation_step(&mut self, step: isize) {
        let notes = NOTES.lock().unwrap();

        let delta = self.selected_note as isize + step;
        self.selected_note = delta.clamp(0, notes.iter().count() as isize - 1) as usize;

        //let relations_infos = RELATIONS_INFOS.lock().unwrap();
        println!("selected {}: {}", self.selected_note, notes[self.selected_note].text);
        //print_notes_by_relation(ctx_ui.selected_note, &notes, &relations_infos[0]);

    }
}





#[derive(Debug)]
pub struct ArgsNoteCreate<T, R, F> {
    text: T,
    relation: R,
    father_index: F,
}
pub type ArgsRaw = ArgsNoteCreate<Option<String>, Option<String>, Option<String>>;
pub type Args <'a> = ArgsNoteCreate<String, Option<&'a RelationInfo>, Option<usize>>;
pub fn input_note_creation_scan() -> ArgsRaw {
    pub fn strip(str: String) -> String {
        str.strip_suffix("\n").unwrap().to_owned()
    }
    let mut result: ArgsRaw = ArgsRaw { text: None, relation: None, father_index: None };
    
    println!("note:");
    let mut in_note = String::new();
    io::stdin().read_line(&mut in_note).expect("failed to read line");

    println!("relation:");
    let mut in_relation = String::new();
    io::stdin().read_line(&mut in_relation).expect("failed to read line");

    println!("father index:");
    let mut in_father_index = String::new();
    io::stdin().read_line(&mut in_father_index).expect("failed to read line");

    in_note = strip(in_note);
    in_relation = strip(in_relation);
    in_father_index = strip(in_father_index);

    result.text = Some(in_note);
    result.relation = Some(in_relation);
    result.father_index = Some(in_father_index);
    dbg!(&result);

    result
}
pub fn input_note_creation_args(args: &mut impl Iterator<Item = String>) -> ArgsRaw {
    let mut result: ArgsRaw = ArgsRaw { text: None, relation: None, father_index: None };
    let mut argwhat: u8 = 0; 

    for (i, arg) in args.enumerate(){
        println!("found a");
        if i == 0 { continue; } // skip default first argument, which is the executable path
        if arg == "-"{
            argwhat+=1;
            continue;
        }
        if argwhat == 2{
            result.father_index = Some(arg.clone()); 
        }
        if argwhat == 1{
            result.relation = Some(arg.clone());
        }
        if argwhat == 0{
            match &mut result.text {
                Some(t) => t.push_str( format!(" {}", arg).as_str()),
                None => result.text = Some(arg.clone()),
            }
        }

    }

    result
}

pub fn eval_args_note_creation<'a>(args_raw: ArgsRaw, notes: &Vec<Note>, relations_infos: &'a Vec<RelationInfo>) -> Result<Args<'a>, String> {


    let Some(text) = args_raw.text else {
        return Err("note needs some text to be created".to_owned());
    };
    

    let Ok(father_index) = args_raw.father_index.map(|i| i.parse::<usize>() ).transpose() else {
        return Err("father index must be an integer".to_owned());
    };
        

    let relation_kind = args_raw.relation.map(|r| relations_infos.iter().find(move |&x| x.name == r)).flatten();


    let father_exists = father_index.map(|i| i < notes.iter().count());
    if relation_kind.is_some() != (father_exists.is_some_and(|x| x == true)) {
        return Err("both father and relation should be specified and exist, or none".to_owned());
    }


    Ok(Args { 
        text: text,
        relation: relation_kind, 
        father_index: father_index,
    })
}
pub fn cli_create_note(args_raw: ArgsRaw) -> Option<NoteRef> {
    let mut notes = NOTES.lock().unwrap();
    let relations_infos = RELATIONS_INFOS.lock().unwrap();

    let Args { text, relation: relation_kind, father_index } = 
        match eval_args_note_creation(args_raw, &notes, &relations_infos){
            Ok(args) => args,
            Err(msg) => {
                println!("{}", msg);
                return None;
            },
        };


    println!("note: {:?}", text);
    println!("relation: {:?}", relation_kind);
    println!("father: {:?}", father_index);


    if let Some(relation_kind) = relation_kind {
        if let Some(father_ref) = father_index {
            let rel = Relation { note_first: father_ref, note_second: notes.iter().count()}; // FIXME: assuming note_second is the last element

            assert!(rel.note_first != rel.note_second);
            relation_kind.registry.borrow_mut().push(rel.clone());
        }
    }

    
    notes.push(Note {text});

    print_note(notes.last().unwrap(), &notes, &relations_infos);


    Some(notes.iter().count())
}
pub fn ui_prompt() {
    println!("1: create note");
    println!("2: up note");
    println!("3: down note");
    println!("4: show notes");
    println!("0: quit");
}
pub fn input_option() -> usize {

    let mut in_option = String::new();
    io::stdin().read_line(&mut in_option).expect("failed to read line");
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


pub fn run_input_option(option: UIOption, ui: &mut CtxUI) -> bool {
    println!("run input");
    match option {
        UIOption::CreateNote => {
            ui.create_note();
        },
        UIOption::RelationUp => {
            ui.relation_step(-1);
        },
        UIOption::RelationDown => {
            ui.relation_step(1);
        },
        UIOption::ShowNotes => {
            ui.show_notes();
        },
        UIOption::Quit => {
            return false
        }

    }
    true
}


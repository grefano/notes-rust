

// qual datastructure usar pra guardar as notas sem reallocar o vetor o tempo inteiro?
// lista encadeada: o encadeamento representaria oq? se for a relação text-after, e quanto as notas fora 




use std::{cell::RefCell, default, fmt::format, io::{self, BufRead}, iter::Enumerate, sync::{LazyLock, Mutex}};

use crate::UIOption::{CreateNote, Quit, RelationDown, RelationUp, ShowNotes};

#[derive(Debug)]
struct Note {
    text: String,
}

type NoteRef = usize;

#[derive(Debug, Clone)]
struct Relation {
    note_first: NoteRef, 
    note_second: NoteRef,
}

#[derive(Debug)]
struct RelationInfo {
    name: String,
    registry: RefCell<Vec<Relation>>,

}
#[derive(Debug)]
struct ArgsNoteCreate<T, R, F> {
    text: T,
    relation: R,
    father_index: F,
}
type ArgsRaw = ArgsNoteCreate<Option<String>, Option<String>, Option<String>>;
type Args <'a> = ArgsNoteCreate<String, Option<&'a RelationInfo>, Option<usize>>;

fn input_note_creation_scan() -> ArgsRaw {
    fn strip(str: String) -> String {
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
fn input_note_creation_args() -> ArgsRaw {
    let mut result: ArgsRaw = ArgsRaw { text: None, relation: None, father_index: None };
    let mut argwhat: u8 = 0; 

    for (i, arg) in std::env::args().enumerate(){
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
                None => result.text = Some(arg),
            }
        }

    }

    result
}

fn eval_args_note_creation<'a>(args_raw: ArgsRaw, notes: &Vec<Note>, relations_infos: &'a Vec<RelationInfo>) -> Result<Args<'a>, String> {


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
fn cli_create_note(args_raw: ArgsRaw) -> Option<NoteRef> {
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

fn print_note<'a>(note: &Note, notes: &Vec<Note>, relations_infos: &'a Vec<RelationInfo>){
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

fn create_sample_notes_and_relations<'a>(){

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

fn print_notes_by_relation(note: NoteRef, notes: &Vec<Note>, relation_info: &RelationInfo) {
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

fn ui_prompt() {
    println!("1: create note");
    println!("2: up note");
    println!("3: down note");
    println!("4: show notes");
    println!("0: quit");
}
fn input_option() -> usize {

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
enum UIOption {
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

static NOTES: LazyLock<Mutex<Vec<Note>>> = LazyLock::new(|| {Mutex::new(Vec::new())});
static RELATIONS_INFOS: LazyLock<Mutex<Vec<RelationInfo>>> = LazyLock::new(|| Mutex::new(Vec::new()));

struct CtxUI {
    selected_note: NoteRef,
}

impl CtxUI {
    fn show_notes(&self) {
        let notes = NOTES.lock().unwrap();
        for n in notes.iter() {
            println!("- {}", n.text)

        }
    }
    fn create_note(&mut self) {

        let args_raw = input_note_creation_scan();
        if let Some(n) = cli_create_note(args_raw){
            self.selected_note = n;
        }
    }
    fn relation_step(&mut self, step: isize) {
        let notes = NOTES.lock().unwrap();

        let delta = self.selected_note as isize + step;
        self.selected_note = delta.clamp(0, notes.iter().count() as isize - 1) as usize;

        //let relations_infos = RELATIONS_INFOS.lock().unwrap();
        println!("selected {}: {}", self.selected_note, notes[self.selected_note].text);
        //print_notes_by_relation(ctx_ui.selected_note, &notes, &relations_infos[0]);

    }
}

fn run_input_option(option: UIOption, ui: &mut CtxUI) -> bool {
    println!("run input");
    match option {
        CreateNote => {
            ui.create_note();
        },
        RelationUp => {
            ui.relation_step(-1);
        },
        RelationDown => {
            ui.relation_step(1);
        },
        ShowNotes => {
            ui.show_notes();
        },
        Quit => {
            return false
        }

    }
    true
}


fn main() {

    create_sample_notes_and_relations();

    let args_raw = input_note_creation_args();
    cli_create_note(args_raw);
    
    let mut ctx_ui = CtxUI { selected_note: 0 };
    loop {
        ui_prompt();
        let in_options = input_option();
        let option = UIOption::try_from(in_options);

        // match input_option(UIOption) -> UIOption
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


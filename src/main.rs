

// qual datastructure usar pra guardar as notas sem reallocar o vetor o tempo inteiro?
// lista encadeada: o encadeamento representaria oq? se for a relação text-after, e quanto as notas fora 




use std::{cell::RefCell, sync::{LazyLock, Mutex}};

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

fn parse_note_creation() -> ArgsRaw {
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
fn cli_create_note() -> () {
    let mut notes = NOTES.lock().unwrap();
    let relations_infos = RELATIONS_INFOS.lock().unwrap();

    let args_raw = parse_note_creation();


    let Args { text, relation: relation_kind, father_index } = 
        match eval_args_note_creation(args_raw, &notes, &relations_infos){
            Ok(args) => args,
            Err(msg) => {
                println!("{}", msg);
                return;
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

static NOTES: LazyLock<Mutex<Vec<Note>>> = LazyLock::new(|| {Mutex::new(Vec::new())});
static RELATIONS_INFOS: LazyLock<Mutex<Vec<RelationInfo>>> = LazyLock::new(|| Mutex::new(Vec::new()));

fn main() {

    create_sample_notes_and_relations();
    cli_create_note();

}


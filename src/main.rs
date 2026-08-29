
// [string] -> {string, string, string} -> {string, relation, note} -> 

use std::{cell::RefCell};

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
        dbg!(&arg);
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
                Some(t) => t.push_str(arg.as_str()),
                None => result.text = Some("".to_owned()),
            }
        }

    }

    result
}

// FIXME: lifetime faz sentido aqui?
// FIXME: é uma boa passar notes_all e relations_info_all?
fn eval_args_note_creation<'a>(args_raw: ArgsRaw, notes_all: &'a Vec<Note>, relations_info_all: &'a Vec<RelationInfo>) -> Result<Args<'a>, String> {


    let Some(text) = args_raw.text else {
        return Err("note needs some text to be created".to_owned());
    };
    

    let Ok(father_index) = args_raw.father_index.map(|i| i.parse::<usize>() ).transpose() else {
        return Err("father index must be an integer".to_owned());
    };
        

    let relation_kind = args_raw.relation.map(|r| relations_info_all.iter().find(|&x| x.name == r)).flatten();


    let father_exists = father_index.map(|i| i < notes_all.iter().count());
    if relation_kind.is_some() != (father_exists.is_some_and(|x| x == true)) {
        return Err("both father and relation should be specified and exist, or none".to_owned());
    }


    Ok(Args { 
        text: text,
        relation: relation_kind, 
        father_index: father_index,
    })
}
fn main() {
    let mut notes_all: Vec<Note> = Vec::new();
    let mut relations_info_all: Vec<RelationInfo> = Vec::new();
    relations_info_all.push(RelationInfo { name: "teste".to_owned(), registry: RefCell::new(Vec::new())});

    // creating sample notes
    notes_all.push(Note { text: "note legal 1".to_owned() });
    notes_all.push(Note { text: "aefpoaejfoij 2".to_owned() });
    notes_all.push(Note { text: "vzlm legau 3".to_owned() });

    relations_info_all[0].registry.borrow_mut().push(Relation { note_first: 0, note_second: 1 });
    relations_info_all[0].registry.borrow_mut().push(Relation { note_first: 1, note_second: 2 });
    

    dbg!(&notes_all);


    let args_raw = parse_note_creation();



    println!("note: {:?}", args_raw.text);
    println!("relation: {:?}", args_raw.relation);
    println!("father: {:?}", args_raw.father_index);

    let Args { text, relation: relation_kind, father_index } = 
        match eval_args_note_creation(args_raw, &notes_all, &relations_info_all){
            Ok(args) => args,
            Err(msg) => {
                println!("{}", msg);
                return;
            },
        };
    
    


    println!("note: {:?}", text);
    println!("relation: {:?}", relation_kind);
    println!("father: {:?}", father_index);


    let father_ref = father_index;
    if let Some(relation_kind) = relation_kind {

        let relation: Option<Relation> = if let Some(father_ref) = father_ref {
            let rel = Relation { note_first: father_ref, note_second: notes_all.iter().count()}; // FIXME:
            // assuming note_second is the last element

            assert!(rel.note_first != rel.note_second);
            relation_kind.registry.borrow_mut().push(rel.clone());

            Some(rel)
        } else {
            None
        };



        dbg!(relation);


    }

    
    notes_all.push(Note {text});

    let note_ref = notes_all.last().unwrap();
        dbg!(note_ref);
    // qual datastructure usar pra guardar as notas sem reallocar o vetor o tempo inteiro?
    // lista encadeada: o encadeamento representaria oq? se for a relação text-after, e quanto as
    // notas fora 


    dbg!(&notes_all);

    println!("NOTE: {}", note_ref.text);
    for r in relations_info_all {
        for n in r.registry.borrow().iter(){
            let note_first = &notes_all[n.note_first];
            let note_second = &notes_all[n.note_second];
            if std::ptr::eq(note_second, note_ref){
                println!("<- {}", String::from_iter(note_first.text.chars().skip(0).take(10)));
                continue;
            }
            if std::ptr::eq(note_first, note_ref){
                println!("-> {}", String::from_iter(note_second.text.chars().skip(0).take(10)));
                continue;
            }
            
        }

    } 


}


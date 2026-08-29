
// [string] -> {string, string, string} -> {string, relation, note} -> 

use std::{cell::RefCell, env::args, iter::Flatten};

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
type Args <'a> = ArgsNoteCreate<Option<String>, Option<&'a RelationInfo>, Option<usize>>; // FIXME:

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


    if args_raw.text == None {
        println!("note needs some text to be created");
        return;
    }
    

    let Ok(father_index) = args_raw.father_index.map(|i| i.parse::<usize>() ).transpose() else {
        println!("father index must be an integer");
        return;

    };
        

    let relation_kind = args_raw.relation.map(|r| relations_info_all.iter().find(|&x| x.name == r)).flatten();


    let father_exists = father_index.map(|i| i < notes_all.iter().count());
    if relation_kind.is_some() != (father_exists.is_some_and(|x| x == true)) {
        println!("both father and relation should be specified and exist, or none");
        return;
    }


    let args: Args = Args { 
        text: args_raw.text,
        relation: relation_kind, 
        father_index: father_index,
    };

    println!("note: {:?}", args.text);
    println!("relation: {:?}", args.relation);
    println!("father: {:?}", args.father_index);

    let note = Note { text: args.text.unwrap() };
    notes_all.push(note);



    let father_ref = father_index;

    let note_ref = notes_all.last().unwrap();
    

    if let Some(relation_kind) = relation_kind {

        let relation: Option<Relation> = if let Some(father_ref) = father_ref {
            let rel = Relation { note_first: father_ref, note_second: notes_all.iter().count()-1 };

            assert!(rel.note_first != rel.note_second);
            relation_kind.registry.borrow_mut().push(rel.clone());

            Some(rel)
        } else {
            None
        };



        dbg!(note_ref);
        dbg!(relation);


    }

    

    // qual datastructure usar pra guardar as notas sem reallocar o vetor o tempo inteiro?
    // lista encadeada: o encadeamento representaria oq? se for a relação text-after, e quanto as
    // notas fora 
    // TODO: mostrar todas as relações NOTACRIADA -> outranota

    println!("{:?}", note_ref.text);
    for r in relations_info_all {
        for n in r.registry.borrow().iter(){
            let note_second = &notes_all[n.note_second];
            if n.note_first != n.note_second{
                continue;
            }

            println!("-> {:?}", String::from_iter(note_second.text.chars().skip(0).take(10)));
            
        }

    } 


}


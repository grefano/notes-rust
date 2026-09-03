use std::{cell::RefCell, sync::{LazyLock, Mutex}};

use crate::print_note;


#[derive(Debug)]
pub struct Note {
    pub text: String,
}

pub type NoteRef = usize;

#[derive(Debug, Clone)]
pub struct Relation {
    pub note_first: NoteRef, 
    pub note_second: NoteRef,
}

#[derive(Debug)]
pub struct RelationInfo {
    pub name: String,
    pub registry: RefCell<Vec<Relation>>,

}
pub static NOTES: LazyLock<Mutex<Vec<Note>>> = LazyLock::new(|| {Mutex::new(Vec::new())});
pub static RELATIONS_INFOS: LazyLock<Mutex<Vec<RelationInfo>>> = LazyLock::new(|| Mutex::new(Vec::new()));


#[derive(Debug)]
pub struct IArgsNoteCreate<T, R, F> {
    pub text: T,
    pub relation: R,
    pub father_index: F,
}
pub type ArgsNoteCreate <'a> = IArgsNoteCreate<String, Option<&'a RelationInfo>, Option<usize>>;
pub fn create_note(ArgsNoteCreate {text, relation: relation_kind, father_index}: ArgsNoteCreate) -> Option<usize>{

    let mut notes = NOTES.lock().unwrap();
    let relations_infos = RELATIONS_INFOS.lock().unwrap();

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

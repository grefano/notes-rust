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
pub type RelationRef = usize;
pub fn get_relation_by_ref<'a>(r: RelationRef, relations: &'a Vec<RelationInfo>) -> &'a RelationInfo {
    &relations[r]
    
}

#[derive(Debug)]
pub struct RelationInfo {
    pub name: String,
    pub registry: RefCell<Vec<Relation>>,

}
pub type RelationInfoRef = usize;
pub static NOTES: LazyLock<Mutex<Vec<Note>>> = LazyLock::new(|| {Mutex::new(Vec::new())});
pub static RELATIONS_INFOS: LazyLock<Mutex<Vec<RelationInfo>>> = LazyLock::new(|| Mutex::new(Vec::new()));


#[derive(Debug)]
pub struct IArgsNoteCreate<T, R, F> {
    pub text: T,
    pub relation: R,
    pub father_index: F,
}
pub type ArgsNoteCreate = IArgsNoteCreate<String, Option<RelationRef>, Option<usize>>;
pub fn create_note(ArgsNoteCreate {text, relation: relation_info, father_index}: ArgsNoteCreate) -> Option<usize>{

    let mut notes = NOTES.lock().unwrap();
    let relations_infos = RELATIONS_INFOS.lock().unwrap();

    println!("note: {:?}", text);
    println!("relation: {:?}", relation_info);
    println!("father: {:?}", father_index);


    if let Some(relation_info) = relation_info {
        if let Some(father_ref) = father_index {
            let rel = Relation { note_first: father_ref, note_second: notes.iter().count()}; // FIXME: assuming note_second is the last element

            assert!(rel.note_first != rel.note_second);
            let relation_info_obj = get_relation_by_ref(relation_info, &relations_infos);
            relation_info_obj.registry.borrow_mut().push(rel.clone());
        }
    }

    
    notes.push(Note {text});

    print_note(notes.last().unwrap(), &notes, &relations_infos);

    Some(notes.iter().count())
}


pub fn note_exists(note: NoteRef) -> bool {
    let notes = NOTES.lock().unwrap();
    note < notes.iter().count()
}
pub fn relation_info_exists(relation_info: RelationInfoRef) -> bool {
    let relations_infos = RELATIONS_INFOS.lock().unwrap();
    relation_info < relations_infos.iter().count()
}


pub fn get_relation_info_by_name<'a>(name: String) -> Option<RelationInfoRef> {
    let relations_infos = RELATIONS_INFOS.lock().unwrap();
    relations_infos.iter().position(move |x|  x.name == name)

}


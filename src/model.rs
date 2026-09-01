use std::{cell::RefCell, sync::{LazyLock, Mutex}};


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
